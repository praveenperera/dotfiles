//! Live scan of the EC2 instances running right now and what they cost per hour
//!
//! Cost Explorer lags actual usage by hours, so a machine started for a build shows up in
//! the billed total long after it ran. This scan reads every enabled region directly and
//! prices each running instance, so the report can say what is burning now.

mod ec2;

use ec2::Ec2;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use chrono::{DateTime, Utc};
use chrono_tz::America::Chicago;
use eyre::{eyre, Result, WrapErr};
use futures::future::join_all;
use rust_decimal::Decimal;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::process::Command;

use crate::cmd::billing::{JsonMoney, LiveUsage, Money};

/// The whole scan gives up after this, so a hung region never stalls the billed report
const SCAN_TIMEOUT: Duration = Duration::from_secs(60);

/// Spot and on-demand prices are only looked up for plain Linux, the only platform priced
const LINUX_PLATFORM: &str = "Linux/UNIX";

/// AWS CLI invocation shared by every live request
#[derive(Debug, Clone)]
pub(super) struct AwsCli {
    program: PathBuf,
    profile: Option<String>,
    scrubbed: BTreeSet<String>,
}

impl AwsCli {
    pub(super) fn new(
        program: PathBuf,
        profile: Option<String>,
        scrubbed: BTreeSet<String>,
    ) -> Self {
        Self {
            program,
            profile,
            scrubbed,
        }
    }

    async fn json<T: DeserializeOwned>(&self, args: &[&str]) -> Result<T> {
        let mut command = Command::new(&self.program);
        command
            .args(args)
            .args(["--output", "json", "--no-cli-pager"]);
        for name in &self.scrubbed {
            command.env_remove(name);
        }
        if let Some(profile) = &self.profile {
            command.args(["--profile", profile]);
        }

        let output = command
            .output()
            .await
            .wrap_err("run AWS CLI; install and configure `aws`, or select a valid --profile")?;
        if !output.status.success() {
            let message = String::from_utf8_lossy(&output.stderr);
            let message = message.trim();
            return Err(eyre!(
                "`aws {}` failed: {}",
                args.first().copied().unwrap_or_default(),
                if message.is_empty() {
                    output.status.to_string()
                } else {
                    message.to_string()
                }
            ));
        }

        serde_json::from_slice(&output.stdout)
            .wrap_err_with(|| format!("parse `aws {}` response", args.join(" ")))
    }
}

/// Instances found running when the scan ran, each with its price or why it has none
#[derive(Debug)]
pub(super) struct LiveScan {
    scanned_at: DateTime<Utc>,
    /// Usage before this instant belongs to an earlier billing month
    counts_from: DateTime<Utc>,
    regions_scanned: usize,
    failed_regions: Vec<RegionFailure>,
    instances: Vec<LiveInstance>,
}

#[derive(Debug)]
struct RegionFailure {
    region: String,
    error: String,
}

#[derive(Debug)]
struct LiveInstance {
    id: String,
    name: Option<String>,
    region: String,
    zone: String,
    instance_type: String,
    market: Market,
    launched_at: DateTime<Utc>,
    rate: Rate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
enum Market {
    OnDemand,
    Spot,
    /// Scheduled or capacity-block instances, which this scan does not price
    Other(String),
}

impl Market {
    fn parse(lifecycle: Option<&str>) -> Self {
        match lifecycle {
            None => Self::OnDemand,
            Some("spot") => Self::Spot,
            Some(other) => Self::Other(other.to_string()),
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::OnDemand => "on-demand",
            Self::Spot => "spot",
            Self::Other(other) => other,
        }
    }
}

#[derive(Debug, Clone)]
enum Rate {
    Hourly(Money),
    /// Never counted as zero: the totals say how many instances lack a price
    Unpriced(String),
}

/// One price lookup that several instances can share
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum PriceKey {
    Spot {
        region: String,
        zone: String,
        instance_type: String,
    },
    OnDemand {
        region: String,
        instance_type: String,
    },
}

impl LiveScan {
    /// Scans every enabled region, giving up after [`SCAN_TIMEOUT`]
    pub(super) async fn load(cli: &AwsCli, counts_from: DateTime<Utc>) -> Result<Self> {
        tokio::time::timeout(
            SCAN_TIMEOUT,
            Self::load_unbounded(cli, counts_from, ec2::DEFAULT_REGIONS),
        )
        .await
        .map_err(|_| eyre!("live EC2 scan took over {}s", SCAN_TIMEOUT.as_secs()))?
    }

    async fn load_unbounded(
        cli: &AwsCli,
        counts_from: DateTime<Utc>,
        hints: &[&'static str],
    ) -> Result<Self> {
        let mut ec2 = Ec2::new(cli, hints).await.ok();
        let discovered = match &mut ec2 {
            Some(client) => client.regions().await.ok(),
            None => None,
        };
        let regions = match discovered {
            Some(regions) => regions,
            None => {
                cli.json::<RegionsResponse>(&["ec2", "describe-regions", "--region", "us-east-1"])
                    .await?
                    .regions
            }
        };
        let regions = regions
            .into_iter()
            .map(|r| r.region_name)
            .collect::<Vec<_>>();
        if regions.is_empty() {
            return Err(eyre!("AWS listed no enabled regions"));
        }

        let scans = join_all(regions.iter().map(|region| {
            let pending = ec2.as_mut().map(|client| client.instances(region));
            async move {
                // retain CLI retries and diagnostics if the direct request fails
                if let Some(request) = pending {
                    match request.await {
                        Ok(instances) => return (region.clone(), Ok(instances)),
                        Err(error) => {
                            log::debug!("EC2 scan in {region} failed: {error:#}; retrying via CLI")
                        }
                    }
                }
                let response = cli
                    .json::<InstancesResponse>(&[
                        "ec2",
                        "describe-instances",
                        "--region",
                        region,
                        "--filters",
                        "Name=instance-state-name,Values=pending,running",
                    ])
                    .await
                    .map(|page| {
                        page.reservations
                            .into_iter()
                            .flat_map(|r| r.instances)
                            .collect::<Vec<_>>()
                    });
                (region.clone(), response)
            }
        }))
        .await;

        let mut failed_regions = Vec::new();
        let mut found = Vec::new();
        for (region, response) in scans {
            match response {
                Ok(response) => found.extend(
                    response
                        .into_iter()
                        .map(|instance| (region.clone(), instance)),
                ),
                Err(error) => failed_regions.push(RegionFailure {
                    region,
                    error: format!("{error:#}"),
                }),
            }
        }

        let keys = found
            .iter()
            .filter_map(|(region, instance)| price_key(region, instance).ok())
            .collect::<BTreeSet<_>>();
        let prices = join_all(keys.into_iter().map(|key| async move {
            let price = lookup_price(cli, &key).await;
            (key, price)
        }))
        .await
        .into_iter()
        .collect::<BTreeMap<_, _>>();

        let instances = found
            .into_iter()
            .map(|(region, instance)| {
                let rate = match price_key(&region, &instance) {
                    Ok(key) => match prices.get(&key) {
                        Some(Ok(hourly)) => Rate::Hourly(hourly.clone()),
                        Some(Err(error)) => Rate::Unpriced(error.clone()),
                        None => Rate::Unpriced("price lookup did not run".to_string()),
                    },
                    Err(reason) => Rate::Unpriced(reason),
                };
                LiveInstance::new(region, instance, rate)
            })
            .collect::<Vec<_>>();

        Ok(Self {
            scanned_at: Utc::now(),
            counts_from,
            regions_scanned: regions.len(),
            failed_regions,
            instances,
        })
    }

    /// Totals over the priced instances, with counts of what they leave out
    pub(super) fn usage(&self) -> Result<LiveUsage> {
        let mut hourly = Money::zero("USD");
        let mut accrued = Money::zero("USD");
        let mut unpriced = 0;

        for instance in &self.instances {
            match &instance.rate {
                Rate::Hourly(rate) => {
                    hourly.add(rate, "live EC2 hourly total")?;
                    accrued.add(&self.accrued(instance, rate)?, "live EC2 usage this month")?;
                }
                Rate::Unpriced(_) => unpriced += 1,
            }
        }

        Ok(LiveUsage {
            instances: self.instances.len(),
            unpriced,
            failed_regions: self.failed_regions.len(),
            hourly,
            accrued,
        })
    }

    /// Hourly price times the time it has run this billing month
    fn accrued(&self, instance: &LiveInstance, hourly: &Money) -> Result<Money> {
        let start = instance.launched_at.max(self.counts_from);
        let seconds = (self.scanned_at - start).num_seconds().max(0);
        let hours = Decimal::from(seconds)
            .checked_div(Decimal::from(3600))
            .ok_or_else(|| eyre!("divide instance runtime into hours"))?;
        let amount = hourly
            .amount()
            .checked_mul(hours)
            .ok_or_else(|| eyre!("instance {} usage is too large", instance.id))?;

        Money::from_decimal(amount, hourly.currency(), "live EC2 instance usage")
    }

    pub(super) fn render(&self, output: &mut String) -> Result<()> {
        use std::fmt::Write as _;

        let usage = self.usage()?;
        writeln!(
            output,
            "\nRunning now (live scan of {} regions at {})",
            self.regions_scanned,
            self.scanned_at
                .with_timezone(&Chicago)
                .format("%-I:%M %p CT")
        )?;

        let mut instances = self.instances.iter().collect::<Vec<_>>();
        instances.sort_by(|left, right| {
            (&left.region, left.launched_at, &left.id).cmp(&(
                &right.region,
                right.launched_at,
                &right.id,
            ))
        });
        for instance in instances {
            let uptime = self.scanned_at - instance.launched_at;
            write!(
                output,
                "  {}  {} {}  {}  up {}h{:02}m",
                instance.id,
                instance.instance_type,
                instance.market.label(),
                instance.zone,
                uptime.num_hours().max(0),
                (uptime.num_minutes() % 60).max(0),
            )?;
            match &instance.rate {
                Rate::Hourly(rate) => write!(
                    output,
                    "  {rate}/hour, {} this month",
                    self.accrued(instance, rate)?
                )?,
                Rate::Unpriced(reason) => write!(output, "  unpriced: {reason}")?,
            }
            if let Some(name) = &instance.name {
                write!(output, "  {name}")?;
            }
            writeln!(output)?;
        }

        writeln!(output, "  {}", usage.summary_line())?;
        for failure in &self.failed_regions {
            writeln!(
                output,
                "  Error: {} not scanned: {}",
                failure.region, failure.error
            )?;
        }

        Ok(())
    }

    pub(super) fn json(&self) -> Result<JsonLiveScan> {
        let usage = self.usage()?;
        Ok(JsonLiveScan {
            scanned_at: self.scanned_at,
            counts_from: self.counts_from,
            regions_scanned: self.regions_scanned,
            complete: usage.is_complete(),
            hourly_cost: usage.hourly.json(),
            month_cost: usage.accrued.json(),
            failed_regions: self
                .failed_regions
                .iter()
                .map(|failure| JsonRegionFailure {
                    region: failure.region.clone(),
                    error: failure.error.clone(),
                })
                .collect(),
            instances: self
                .instances
                .iter()
                .map(|instance| {
                    let (hourly_cost, month_cost, unpriced_reason) = match &instance.rate {
                        Rate::Hourly(rate) => (
                            Some(rate.json()),
                            Some(self.accrued(instance, rate)?.json()),
                            None,
                        ),
                        Rate::Unpriced(reason) => (None, None, Some(reason.clone())),
                    };
                    Ok(JsonLiveInstance {
                        id: instance.id.clone(),
                        name: instance.name.clone(),
                        region: instance.region.clone(),
                        zone: instance.zone.clone(),
                        instance_type: instance.instance_type.clone(),
                        market: instance.market.clone(),
                        launched_at: instance.launched_at,
                        hourly_cost,
                        month_cost,
                        unpriced_reason,
                    })
                })
                .collect::<Result<_>>()?,
        })
    }
}

fn deserialize_tags<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<WireTag>, D::Error> {
    use serde::de::{value::MapAccessDeserializer, MapAccess, SeqAccess, Visitor};
    use std::fmt;

    struct Tags;
    impl<'de> Visitor<'de> for Tags {
        type Value = Vec<WireTag>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("an AWS CLI tag list or EC2 tag set")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut tags = Vec::new();
            while let Some(tag) = seq.next_element()? {
                tags.push(tag);
            }
            Ok(tags)
        }

        fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
            Ok(ec2::Items::deserialize(MapAccessDeserializer::new(map))?.items)
        }
    }
    deserializer.deserialize_any(Tags)
}

impl LiveInstance {
    fn new(region: String, instance: WireInstance, rate: Rate) -> Self {
        let name = instance
            .tags
            .into_iter()
            .find(|tag| tag.key == "Name")
            .map(|tag| tag.value)
            .filter(|name| !name.is_empty());

        Self {
            id: instance.instance_id,
            name,
            region,
            zone: instance.placement.availability_zone,
            instance_type: instance.instance_type,
            market: Market::parse(instance.instance_lifecycle.as_deref()),
            launched_at: instance.launch_time,
            rate,
        }
    }
}

/// The lookup that prices an instance, or why none can
fn price_key(region: &str, instance: &WireInstance) -> Result<PriceKey, String> {
    let platform = instance
        .platform_details
        .as_deref()
        .unwrap_or(LINUX_PLATFORM);
    if platform != LINUX_PLATFORM {
        return Err(format!("{platform} instances are not priced"));
    }

    match Market::parse(instance.instance_lifecycle.as_deref()) {
        Market::Spot => Ok(PriceKey::Spot {
            region: region.to_string(),
            zone: instance.placement.availability_zone.clone(),
            instance_type: instance.instance_type.clone(),
        }),
        Market::OnDemand => Ok(PriceKey::OnDemand {
            region: region.to_string(),
            instance_type: instance.instance_type.clone(),
        }),
        Market::Other(other) => Err(format!("{other} instances are not priced")),
    }
}

async fn lookup_price(cli: &AwsCli, key: &PriceKey) -> Result<Money, String> {
    let price = match key {
        PriceKey::Spot {
            region,
            zone,
            instance_type,
        } => spot_price(cli, region, zone, instance_type).await,
        PriceKey::OnDemand {
            region,
            instance_type,
        } => on_demand_price(cli, region, instance_type).await,
    };

    price.map_err(|error| format!("{error:#}"))
}

async fn spot_price(cli: &AwsCli, region: &str, zone: &str, instance_type: &str) -> Result<Money> {
    let now = Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let response: SpotPriceResponse = cli
        .json(&[
            "ec2",
            "describe-spot-price-history",
            "--region",
            region,
            "--availability-zone",
            zone,
            "--instance-types",
            instance_type,
            "--product-descriptions",
            LINUX_PLATFORM,
            "--start-time",
            &now,
        ])
        .await?;

    // the newest entry is the price in effect now
    let current = response
        .spot_price_history
        .into_iter()
        .max_by_key(|entry| entry.timestamp)
        .ok_or_else(|| eyre!("no spot price for {instance_type} in {zone}"))?;

    Money::new(&current.spot_price, "USD", "EC2 spot price")
}

async fn on_demand_price(cli: &AwsCli, region: &str, instance_type: &str) -> Result<Money> {
    let instance_filter = format!("Type=TERM_MATCH,Field=instanceType,Value={instance_type}");
    let region_filter = format!("Type=TERM_MATCH,Field=regionCode,Value={region}");
    let response: PricingResponse = cli
        .json(&[
            "pricing",
            "get-products",
            "--region",
            "us-east-1",
            "--service-code",
            "AmazonEC2",
            "--filters",
            &instance_filter,
            &region_filter,
            "Type=TERM_MATCH,Field=operatingSystem,Value=Linux",
            "Type=TERM_MATCH,Field=tenancy,Value=Shared",
            "Type=TERM_MATCH,Field=preInstalledSw,Value=NA",
            "Type=TERM_MATCH,Field=capacitystatus,Value=Used",
        ])
        .await?;

    let [product] = response.price_list.as_slice() else {
        return Err(eyre!(
            "AWS Pricing listed {} Linux on-demand products for {instance_type} in {region}; expected one",
            response.price_list.len()
        ));
    };
    let product: PriceProduct =
        serde_json::from_str(product).wrap_err("parse AWS Pricing product")?;
    let hourly = product
        .terms
        .on_demand
        .into_values()
        .flat_map(|term| term.price_dimensions.into_values())
        .filter(|dimension| dimension.unit == "Hrs")
        .filter_map(|mut dimension| dimension.price_per_unit.remove("USD"))
        .collect::<Vec<_>>();
    let [hourly] = hourly.as_slice() else {
        return Err(eyre!(
            "AWS Pricing listed {} hourly USD prices for {instance_type} in {region}; expected one",
            hourly.len()
        ));
    };

    Money::new(hourly, "USD", "EC2 on-demand price")
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RegionsResponse {
    regions: Vec<WireRegion>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WireRegion {
    #[serde(alias = "regionName")]
    region_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct InstancesResponse {
    #[serde(default)]
    reservations: Vec<WireReservation>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WireReservation {
    #[serde(default)]
    instances: Vec<WireInstance>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WireInstance {
    #[serde(alias = "instanceId")]
    instance_id: String,
    #[serde(alias = "instanceType")]
    instance_type: String,
    #[serde(alias = "launchTime")]
    launch_time: DateTime<Utc>,
    #[serde(alias = "instanceLifecycle")]
    instance_lifecycle: Option<String>,
    #[serde(alias = "placement")]
    placement: WirePlacement,
    #[serde(alias = "platformDetails")]
    platform_details: Option<String>,
    #[serde(default, alias = "tagSet", deserialize_with = "deserialize_tags")]
    tags: Vec<WireTag>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WirePlacement {
    #[serde(alias = "availabilityZone")]
    availability_zone: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WireTag {
    #[serde(alias = "key")]
    key: String,
    #[serde(alias = "value")]
    value: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct SpotPriceResponse {
    #[serde(default)]
    spot_price_history: Vec<WireSpotPrice>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct WireSpotPrice {
    spot_price: String,
    timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct PricingResponse {
    #[serde(default)]
    price_list: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct PriceProduct {
    terms: PriceTerms,
}

#[derive(Debug, Deserialize)]
struct PriceTerms {
    #[serde(rename = "OnDemand", default)]
    on_demand: BTreeMap<String, PriceTerm>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PriceTerm {
    price_dimensions: BTreeMap<String, PriceDimension>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PriceDimension {
    unit: String,
    price_per_unit: BTreeMap<String, String>,
}

#[derive(Debug, Serialize)]
pub(super) struct JsonLiveScan {
    scanned_at: DateTime<Utc>,
    counts_from: DateTime<Utc>,
    regions_scanned: usize,
    /// False when a region failed or an instance has no price, so the costs are low
    complete: bool,
    hourly_cost: JsonMoney,
    month_cost: JsonMoney,
    failed_regions: Vec<JsonRegionFailure>,
    instances: Vec<JsonLiveInstance>,
}

#[derive(Debug, Serialize)]
struct JsonRegionFailure {
    region: String,
    error: String,
}

#[derive(Debug, Serialize)]
struct JsonLiveInstance {
    id: String,
    name: Option<String>,
    region: String,
    zone: String,
    instance_type: String,
    market: Market,
    launched_at: DateTime<Utc>,
    hourly_cost: Option<JsonMoney>,
    month_cost: Option<JsonMoney>,
    unpriced_reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use chrono::{DateTime, Duration, Utc};
    use serde_json::json;

    use super::{AwsCli, LiveScan};

    /// A stand-in `aws` that answers each request from a fixture keyed by its arguments
    struct FakeAws {
        dir: PathBuf,
    }

    impl FakeAws {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "cmd-live-{name}-{}-{}",
                std::process::id(),
                Utc::now().timestamp_nanos_opt().unwrap()
            ));
            fs::create_dir_all(&dir).unwrap();
            let script = dir.join("aws");
            fs::write(
                &script,
                concat!(
                    "#!/bin/sh\n",
                    "dir=$(dirname \"$0\")\n",
                    "key=\"$1-$2\"\n",
                    "while [ $# -gt 0 ]; do\n",
                    "  case \"$1\" in\n",
                    "    --region) [ \"$key\" = ec2-describe-instances ] && key=\"$key-$2\"; shift ;;\n",
                    "    --availability-zone|--instance-types) key=\"$key-$2\"; shift ;;\n",
                    "    Type=TERM_MATCH,Field=instanceType,Value=*) key=\"$key-${1##*=}\" ;;\n",
                    "  esac\n",
                    "  shift\n",
                    "done\n",
                    "if [ -f \"$dir/$key.err\" ]; then cat \"$dir/$key.err\" >&2; exit 255; fi\n",
                    "cat \"$dir/$key.json\"\n",
                ),
            )
            .unwrap();
            fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();

            Self { dir }
        }

        fn answer(&self, key: &str, body: serde_json::Value) -> &Self {
            fs::write(self.dir.join(format!("{key}.json")), body.to_string()).unwrap();
            self
        }

        fn fail(&self, key: &str, message: &str) -> &Self {
            fs::write(self.dir.join(format!("{key}.err")), message).unwrap();
            self
        }

        fn cli(&self) -> AwsCli {
            AwsCli::new(self.dir.join("aws"), None, Default::default())
        }

        fn path(&self) -> &Path {
            &self.dir
        }
    }

    impl Drop for FakeAws {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.path());
        }
    }

    fn instance(
        id: &str,
        kind: &str,
        zone: &str,
        launched: DateTime<Utc>,
        lifecycle: Option<&str>,
        platform: &str,
    ) -> serde_json::Value {
        let mut value = json!({
            "InstanceId": id,
            "InstanceType": kind,
            "LaunchTime": launched.to_rfc3339(),
            "Placement": {"AvailabilityZone": zone},
            "PlatformDetails": platform,
            "State": {"Name": "running"},
            "Tags": [{"Key": "Name", "Value": format!("{id}-name")}]
        });
        if let Some(lifecycle) = lifecycle {
            value["InstanceLifecycle"] = json!(lifecycle);
        }
        value
    }

    #[tokio::test]
    async fn prices_spot_and_on_demand_and_flags_what_it_cannot_price() {
        let now = Utc::now();
        let month_start = now - Duration::hours(30);
        let fake = FakeAws::new("prices");
        fake.answer(
            "ec2-describe-regions",
            json!({"Regions": [
                {"RegionName": "us-east-1"},
                {"RegionName": "us-west-2"},
                {"RegionName": "eu-west-1"}
            ]}),
        )
        .answer(
            "ec2-describe-instances-us-east-1",
            json!({"Reservations": [{"Instances": [
                instance("i-spot", "i3en.24xlarge", "us-east-1a", now - Duration::hours(2), Some("spot"), "Linux/UNIX"),
                instance("i-win", "m5.large", "us-east-1b", now - Duration::hours(1), None, "Windows"),
            ]}]}),
        )
        .answer(
            "ec2-describe-instances-us-west-2",
            json!({"Reservations": [{"Instances": [
                // launched before this month, so only the month's 30 hours count
                instance("i-od", "t3.micro", "us-west-2a", now - Duration::hours(100), None, "Linux/UNIX"),
            ]}]}),
        )
        .fail("ec2-describe-instances-eu-west-1", "UnauthorizedOperation")
        .answer(
            "ec2-describe-spot-price-history-us-east-1a-i3en.24xlarge",
            json!({"SpotPriceHistory": [
                {"SpotPrice": "2.000000", "Timestamp": (now - Duration::hours(3)).to_rfc3339()},
                {"SpotPrice": "2.045200", "Timestamp": (now - Duration::minutes(20)).to_rfc3339()}
            ]}),
        )
        .answer(
            "pricing-get-products-t3.micro",
            json!({"PriceList": [json!({"terms": {"OnDemand": {"T": {"priceDimensions": {
                "D": {"unit": "Hrs", "pricePerUnit": {"USD": "0.0104000000"}}
            }}}}}).to_string()]}),
        );

        let scan = LiveScan::load_unbounded(&fake.cli(), month_start, &[])
            .await
            .unwrap();
        let usage = scan.usage().unwrap();

        assert_eq!(usage.instances, 3);
        assert_eq!(usage.unpriced, 1);
        assert_eq!(usage.failed_regions, 1);
        assert_eq!(usage.hourly.amount().to_string(), "2.0556");
        // 2h of spot at 2.0452 plus 30h of on-demand at 0.0104
        assert_eq!(usage.accrued.amount().round_dp(2).to_string(), "4.40");

        let mut rendered = String::new();
        scan.render(&mut rendered).unwrap();
        assert!(rendered.contains("Running now (live scan of 3 regions at "));
        assert!(rendered.contains(
            "  i-spot  i3en.24xlarge spot  us-east-1a  up 2h00m  $2.04 USD/hour, $4.09 USD this month  i-spot-name\n"
        ));
        assert!(rendered.contains("  i-win  m5.large on-demand  us-east-1b  up 1h00m  unpriced: Windows instances are not priced"));
        assert!(rendered.contains("  i-od  t3.micro on-demand  us-west-2a  up 100h00m  $0.01 USD/hour, $0.31 USD this month"));
        assert!(rendered.contains(
            "  3 instances at $2.05 USD/hour, $4.40 USD this month (1 unpriced, 1 region not scanned; costs are low)\n"
        ));
        assert!(rendered
            .contains("  Error: eu-west-1 not scanned: `aws ec2` failed: UnauthorizedOperation"));

        let json = serde_json::to_value(scan.json().unwrap()).unwrap();
        assert_eq!(json["complete"], false);
        assert_eq!(json["regions_scanned"], 3);
        assert_eq!(json["instances"].as_array().unwrap().len(), 3);
        let spot = json["instances"]
            .as_array()
            .unwrap()
            .iter()
            .find(|instance| instance["id"] == "i-spot")
            .unwrap();
        assert_eq!(spot["market"], "spot");
        assert_eq!(spot["hourly_cost"]["value"], json!(2.0452));
    }

    #[tokio::test]
    async fn reports_nothing_running_as_a_complete_zero() {
        let fake = FakeAws::new("empty");
        fake.answer(
            "ec2-describe-regions",
            json!({"Regions": [{"RegionName": "us-east-1"}]}),
        )
        .answer(
            "ec2-describe-instances-us-east-1",
            json!({"Reservations": []}),
        );

        let scan = LiveScan::load_unbounded(&fake.cli(), Utc::now(), &[])
            .await
            .unwrap();
        let usage = scan.usage().unwrap();

        assert_eq!(usage.instances, 0);
        assert!(usage.is_complete());
        let mut rendered = String::new();
        scan.render(&mut rendered).unwrap();
        assert!(rendered.ends_with("  no instances\n"));
    }
}
