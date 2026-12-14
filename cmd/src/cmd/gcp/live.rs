//! Running GCE instances across all zones, independent of the delayed billing export

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::time::Duration;

use chrono::{DateTime, Utc};
use eyre::{ensure, eyre, Result, WrapErr};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{json, Value};

use super::{Google, PROJECT};
use crate::cmd::billing::{BillingPeriod, LiveUsage, Money};

// requesting only scan fields keeps local status filtering inexpensive
const SCAN_FIELDS: &str = concat!(
    "nextPageToken,unreachables,items/*(warning/code,instances(",
    "name,status,zone,machineType,lastStartTimestamp,creationTimestamp,",
    "scheduling(provisioningModel,preemptible)))"
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page {
    #[serde(default)]
    items: BTreeMap<String, Zone>,
    next_page_token: Option<String>,
    #[serde(default)]
    unreachables: Vec<String>,
}

#[derive(Deserialize)]
struct Zone {
    #[serde(default)]
    instances: Vec<WireInstance>,
    warning: Option<Warning>,
}

#[derive(Deserialize)]
struct Warning {
    code: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireInstance {
    name: String,
    status: String,
    zone: String,
    machine_type: String,
    last_start_timestamp: Option<DateTime<Utc>>,
    creation_timestamp: DateTime<Utc>,
    #[serde(default)]
    scheduling: Scheduling,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scheduling {
    provisioning_model: Option<String>,
    #[serde(default)]
    preemptible: bool,
}

impl Scheduling {
    fn market(&self) -> &str {
        match self.provisioning_model.as_deref() {
            Some("SPOT") => "spot",
            Some("FLEX_START") => "flex-start",
            None | Some("STANDARD") if self.preemptible => "spot",
            None | Some("STANDARD") => "on-demand",
            Some(other) => other,
        }
    }
}

struct Instance {
    name: String,
    zone: String,
    machine_type: String,
    market: String,
    launched_at: DateTime<Utc>,
    costs: Option<(Money, Money)>,
}

pub(super) struct LiveScan {
    pub(super) usage: LiveUsage,
    scanned_at: DateTime<Utc>,
    instances: Vec<Instance>,
}

impl LiveScan {
    pub(super) async fn load(google: &Google, period: BillingPeriod) -> Result<Self> {
        let url = format!(
            "https://www.googleapis.com/compute/v1/projects/{PROJECT}/aggregated/instances"
        );
        tokio::time::timeout(Duration::from_secs(60), Self::fetch(google, &url, period))
            .await
            .wrap_err("live GCE scan timed out")?
    }

    async fn fetch(google: &Google, url: &str, period: BillingPeriod) -> Result<Self> {
        let mut seen = BTreeSet::new();
        let mut token: Option<String> = None;
        let mut found = Vec::new();
        loop {
            let mut url = reqwest::Url::parse_with_params(
                url,
                [("returnPartialSuccess", "false"), ("fields", SCAN_FIELDS)],
            )?;
            if let Some(token) = &token {
                url.query_pairs_mut().append_pair("pageToken", token);
            }
            let page: Page = google
                .send(google.http.get(url))
                .await
                .wrap_err("list running GCE instances")?;
            ensure!(
                page.unreachables.is_empty(),
                "GCE could not scan {:?}",
                page.unreachables
            );
            for (scope, zone) in page.items {
                if let Some(warning) = zone.warning {
                    ensure!(
                        warning.code == "NO_RESULTS_ON_PAGE",
                        "GCE {scope}: {}",
                        warning.code
                    );
                }
                found.extend(
                    zone.instances
                        .into_iter()
                        .filter(|vm| vm.status == "RUNNING"),
                );
            }
            let Some(next) = page.next_page_token.filter(|s| !s.is_empty()) else {
                break;
            };
            ensure!(seen.insert(next.clone()), "GCE repeated a pagination token");
            token = Some(next);
        }
        Self::new(found, period, Utc::now())
    }

    fn new(
        found: Vec<WireInstance>,
        period: BillingPeriod,
        scanned_at: DateTime<Utc>,
    ) -> Result<Self> {
        let month_start = period.start.and_time(chrono::NaiveTime::MIN).and_utc();
        let mut usage = LiveUsage {
            instances: found.len(),
            unpriced: 0,
            failed_regions: 0,
            hourly: Money::zero("USD"),
            accrued: Money::zero("USD"),
        };
        let mut instances = Vec::new();
        for vm in found {
            let zone = resource_name(&vm.zone)?;
            let machine_type = resource_name(&vm.machine_type)?;
            let market = vm.scheduling.market();
            let launched_at = vm.last_start_timestamp.unwrap_or(vm.creation_timestamp);
            let costs = if let Some(rate) = estimate(machine_type, zone, market) {
                let hourly = Money::new(rate, "USD", "GCE hourly estimate")?;
                let seconds = (scanned_at - launched_at.max(month_start))
                    .num_seconds()
                    .max(0);
                let accrued = Money::from_decimal(
                    hourly.amount() * Decimal::from(seconds) / Decimal::from(3600),
                    "USD",
                    "GCE month estimate",
                )?;
                usage.hourly.add(&hourly, "GCE hourly total")?;
                usage.accrued.add(&accrued, "GCE month total")?;
                Some((hourly, accrued))
            } else {
                usage.unpriced += 1;
                None
            };
            instances.push(Instance {
                name: vm.name,
                zone: zone.into(),
                machine_type: machine_type.into(),
                market: market.into(),
                launched_at,
                costs,
            });
        }
        instances.sort_by(|a, b| (&a.zone, &a.name).cmp(&(&b.zone, &b.name)));
        Ok(Self {
            usage,
            scanned_at,
            instances,
        })
    }

    pub(super) fn render(&self, output: &mut String) -> Result<()> {
        writeln!(output, "\nRunning now (GCE live scan, estimated rates)")?;
        for vm in &self.instances {
            write!(
                output,
                "  {}  {} {}  {}  ",
                vm.name, vm.machine_type, vm.market, vm.zone
            )?;
            match &vm.costs {
                Some((hourly, accrued)) => writeln!(output, "{hourly}/hour, {accrued} this month")?,
                None => writeln!(output, "unpriced: no estimate for this configuration")?,
            }
        }
        writeln!(output, "  {}", self.usage.summary_line())?;
        Ok(())
    }

    pub(super) fn json(&self) -> Value {
        let instances = self
            .instances
            .iter()
            .map(|vm| {
                json!({
                    "name": vm.name, "zone": vm.zone, "machine_type": vm.machine_type,
                    "market": vm.market, "launched_at": vm.launched_at,
                    "hourly_cost": vm.costs.as_ref().map(|(hourly, _)| hourly.json()),
                    "month_cost": vm.costs.as_ref().map(|(_, accrued)| accrued.json()),
                })
            })
            .collect::<Vec<_>>();
        json!({
            "status": "ok", "scanned_at": self.scanned_at, "estimated": true,
            "complete": self.usage.is_complete(), "unpriced": self.usage.unpriced,
            "hourly_cost": self.usage.hourly.json(), "month_cost": self.usage.accrued.json(),
            "instances": instances,
        })
    }
}

fn resource_name(url: &str) -> Result<&str> {
    url.rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| eyre!("empty GCE resource name"))
}

/// Dec 2026 USD estimates: regional G4 Spot catalog rates (compute only) and
/// conservative Cloudlease class ceilings for the other supported machines
fn estimate(machine: &str, zone: &str, market: &str) -> Option<&'static str> {
    let region = zone.rsplit_once('-')?.0;
    match (machine, market, region) {
        ("g4-standard-48", "spot", "us-east1" | "us-west1") => Some("1.22592"),
        ("g4-standard-48", "spot", "us-central1") => Some("1.73788"),
        ("g2-standard-4", "spot", "us-central1" | "us-east1" | "us-west1") => Some("0.60"),
        ("g2-standard-4", "flex-start", "us-central1" | "us-east1") => Some("0.80"),
        ("n2-standard-4", "spot", "us-central1" | "us-east1") => Some("0.12"),
        ("e2-standard-4", "on-demand", "us-central1" | "us-east1") => Some("0.18"),
        ("n4d-highcpu-32", "spot", "us-east1") => Some("0.60"),
        ("n4d-highcpu-64", "spot", "us-east1") => Some("1.10"),
        (_, "spot", "us-central1" | "us-east1") => match machine {
            "c3d-highcpu-4" => Some("0.12"),
            "c3d-highcpu-8" => Some("0.20"),
            "c3d-highcpu-16" => Some("0.35"),
            "c3d-highcpu-30" => Some("0.60"),
            "c3d-highcpu-60" => Some("1.15"),
            "c3d-highcpu-90" => Some("1.70"),
            "c3d-standard-16-lssd" => Some("0.45"),
            "c3d-standard-30-lssd" => Some("0.80"),
            "c3d-standard-60-lssd" => Some("1.55"),
            "c3d-standard-90-lssd" => Some("2.40"),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, query_param, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn vm(name: &str, machine: &str, market: &str) -> Value {
        json!({
            "name": name, "status": "RUNNING",
            "zone": "https://compute.googleapis.com/compute/v1/projects/p/zones/us-east1-b",
            "machineType": format!("zones/us-east1-b/machineTypes/{machine}"),
            "scheduling": {"provisioningModel": market},
            "creationTimestamp": "2026-11-20T00:00:00Z",
            "lastStartTimestamp": "2026-12-01T00:00:00-06:00"
        })
    }

    #[tokio::test]
    async fn lists_running_standalone_and_cloudlease_machines_across_pages() {
        let server = MockServer::start().await;
        let mut stopped = vm("old", "g4-standard-48", "SPOT");
        stopped["status"] = json!("TERMINATED");
        Mock::given(method("GET"))
            .and(header("authorization", "Bearer personal"))
            .and(query_param_is_missing("filter"))
            .and(query_param("fields", SCAN_FIELDS))
            .and(query_param("returnPartialSuccess", "false"))
            .and(query_param_is_missing("pageToken"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": {"zones/us-east1-b": {"instances": [
                    vm("gpu", "g4-standard-48", "SPOT"), stopped
                ]}}, "nextPageToken": "another page"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(query_param("pageToken", "another page"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": {"zones/us-east1-b": {"instances": [
                    vm("cloudlease", "e2-standard-4", "STANDARD"),
                    vm("unrecognized", "custom-2-8192", "STANDARD")
                ]}}
            })))
            .expect(1)
            .mount(&server)
            .await;
        let google = Google {
            http: reqwest::Client::new(),
            token: "personal".into(),
        };
        let period = BillingPeriod::current_month("2026-12-01".parse().unwrap()).unwrap();
        let scan = LiveScan::fetch(&google, &server.uri(), period)
            .await
            .unwrap();
        let data = scan.json();
        assert_eq!(data["complete"], false);
        assert_eq!(data["instances"].as_array().unwrap().len(), 3);
        assert_eq!(data["instances"][0]["market"], "on-demand");
        assert_eq!(data["instances"][1]["name"], "gpu");
        assert_eq!(data["instances"][1]["market"], "spot");
        assert_eq!(data["instances"][1]["hourly_cost"]["value"], json!(1.22592));
        assert!(data["instances"][2]["hourly_cost"].is_null());
        assert_eq!(data["hourly_cost"]["value"], json!(1.40592));
        let mut human = String::new();
        scan.render(&mut human).unwrap();
        assert!(human.contains("cloudlease  e2-standard-4 on-demand  us-east1-b  $0.18 USD/hour"));
        assert!(human.contains("gpu  g4-standard-48 spot  us-east1-b  $1.22 USD/hour"));
        assert!(human.contains("1 unpriced"));
    }

    #[test]
    fn accrues_from_the_later_of_last_start_and_utc_month_start() {
        let mut spot = vm("cpu", "n2-standard-4", "STANDARD");
        spot["scheduling"]["preemptible"] = json!(true);
        spot["lastStartTimestamp"] = json!("2026-11-30T05:00:00Z");
        let scan = LiveScan::new(
            vec![
                serde_json::from_value(spot).unwrap(),
                serde_json::from_value(vm("flex", "g2-standard-4", "FLEX_START")).unwrap(),
            ],
            BillingPeriod::current_month("2026-12-01".parse().unwrap()).unwrap(),
            "2026-12-01T08:00:00Z".parse().unwrap(),
        )
        .unwrap();
        // 8 hours at $0.12 plus 2 hours since restart at $0.80
        assert_eq!(scan.usage.accrued.to_string(), "$2.56 USD");
        assert_eq!(scan.json()["instances"][1]["market"], "flex-start");
        assert!(scan.usage.is_complete());
    }
}
