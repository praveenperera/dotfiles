use std::fmt::Write as _;

use chrono::Utc;
use clap::Args;
use eyre::{ensure, eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{live::LiveScan, Config, Google, BILLING_ACCOUNT, PROJECT, TABLE_ENV};
use crate::cmd::billing::{
    write_stdout, BillingOutput, BillingPeriod, JsonMoney, LiveOutcome, Money,
    ProviderBillingSummary, ProviderOutcome,
};

/// Arguments for the personal GCP billing report
#[derive(Debug, Clone, Args)]
pub struct BillingArgs {
    /// Output format
    #[arg(long, value_enum, default_value_t)]
    pub output: BillingOutput,

    /// Skip the live scan of running Compute Engine instances
    #[arg(long)]
    pub no_live: bool,
}

#[derive(Debug)]
struct Costs {
    gross: Money,
    /// Signed as exported by Google, normally negative
    credits: Money,
    net: Money,
}

struct BillingReport {
    period: BillingPeriod,
    // an empty query result is no usage; an absent export is not
    costs: Result<Option<Costs>, String>,
    live: Option<Result<LiveScan, String>>,
}

pub(crate) async fn run(args: BillingArgs) -> Result<()> {
    let report = load_report(args.no_live).await?;
    let rendered = match args.output {
        BillingOutput::Human => report.render()?,
        BillingOutput::Json => report.render_json()?,
    };
    write_stdout(&rendered)?;
    ensure!(report.costs.is_ok(), "GCP billed cost unavailable");
    Ok(())
}

pub(crate) async fn summary() -> ProviderOutcome {
    match load_report(false).await {
        Ok(report) => report.into_outcome(),
        Err(error) => ProviderOutcome::Error(format!("{error:#}"), None),
    }
}

async fn load_report(no_live: bool) -> Result<BillingReport> {
    let period = BillingPeriod::current_month(Utc::now().date_naive())?;
    let config = Config::load()?;
    let google = config.authenticate().await?;
    let url = format!("https://www.googleapis.com/bigquery/v2/projects/{PROJECT}/queries");
    let costs = query(&google, &url, &config, period);
    let live = async {
        if no_live {
            return None;
        }
        Some(
            LiveScan::load(&google, period)
                .await
                .map_err(|e| format!("{e:#}")),
        )
    };
    let (costs, live) = tokio::join!(costs, live);
    Ok(BillingReport {
        period,
        costs: costs.map_err(|e| format!("{e:#}")),
        live,
    })
}

async fn query(
    google: &Google,
    url: &str,
    config: &Config,
    period: BillingPeriod,
) -> Result<Option<Costs>> {
    let table = config.table.as_deref().ok_or_else(|| {
        eyre!("enable Standard usage cost export in Billing → Billing export → BigQuery export and set {TABLE_ENV}")
    })?;
    // sum each line's credits separately: a cross join would multiply gross
    // cost for multiple credits and drop usage without credits
    let sql = format!(
        "SELECT currency, SUM(CAST(cost AS NUMERIC)) AS gross,
                SUM(IFNULL((SELECT SUM(CAST(c.amount AS NUMERIC)) FROM UNNEST(credits) AS c), 0)) AS applied
         FROM `{table}`
         WHERE billing_account_id = '{BILLING_ACCOUNT}' AND project.id = '{PROJECT}'
           AND usage_start_time >= TIMESTAMP('{}', 'UTC')
           AND usage_start_time < TIMESTAMP('{}', 'UTC')
         GROUP BY currency",
        period.start, period.end_exclusive()?
    );
    let request = google.http.post(url).json(&json!({
        "query": sql, "useLegacySql": false, "timeoutMs": 30000,
        "jobCreationMode": "JOB_CREATION_OPTIONAL"
    }));
    let response: QueryResponse = google
        .send(request)
        .await
        .wrap_err("query GCP BigQuery billing export")?;
    response.costs()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct QueryResponse {
    job_complete: bool,
    total_rows: Option<String>,
    #[serde(default)]
    rows: Vec<Row>,
}

#[derive(Deserialize)]
struct Row {
    f: [Cell; 3],
}

#[derive(Deserialize)]
struct Cell {
    v: String,
}

impl QueryResponse {
    fn costs(self) -> Result<Option<Costs>> {
        ensure!(
            self.job_complete,
            "BigQuery billing query did not finish; retry the report"
        );
        ensure!(
            self.total_rows == Some(self.rows.len().to_string()),
            "incomplete BigQuery billing response"
        );
        let mut rows = self.rows.into_iter();
        let Some(Row {
            f: [currency, gross, credits],
        }) = rows.next()
        else {
            return Ok(None);
        };
        ensure!(
            rows.next().is_none(),
            "GCP billing export uses mixed currencies"
        );
        let gross = Money::new(&gross.v, &currency.v, "GCP gross cost")?;
        let credits = Money::new(&credits.v, &currency.v, "GCP credits")?;
        let mut net = gross.clone();
        net.add(&credits, "GCP net cost")?;
        Ok(Some(Costs {
            gross,
            credits,
            net,
        }))
    }
}

impl BillingReport {
    fn into_outcome(self) -> ProviderOutcome {
        let live = self.live.map(|result| match result {
            Ok(scan) => LiveOutcome::Ok(scan.usage),
            Err(error) => LiveOutcome::Error(error),
        });
        let period = Some(self.period);
        let summary = match self.costs {
            Ok(Some(costs)) => {
                ProviderBillingSummary::new(period, Some(costs.gross)).with_net_cost(costs.net)
            }
            Ok(None) => ProviderBillingSummary::new(period, None),
            Err(error) => return ProviderOutcome::Error(error, live),
        };
        ProviderOutcome::Ok(match live {
            Some(live) => summary.with_live(live),
            None => summary,
        })
    }

    fn render(&self) -> Result<String> {
        let mut output = String::new();
        writeln!(output, "GCP billing usage ({PROJECT})")?;
        writeln!(
            output,
            "Period: {} through {} (UTC)",
            self.period.start, self.period.usage_through
        )?;
        match &self.costs {
            Ok(Some(costs)) => {
                writeln!(output, "Total cost: {}", costs.gross)?;
                writeln!(output, "Credits: {}", costs.credits)?;
                writeln!(output, "Billed after credits: {}", costs.net)?;
            }
            Ok(None) => writeln!(output, "No billable usage found")?,
            Err(error) => writeln!(output, "Billed cost unavailable: {error}")?,
        }
        match &self.live {
            Some(Ok(scan)) => scan.render(&mut output)?,
            Some(Err(error)) => writeln!(output, "\nRunning now: unavailable: {error}")?,
            None => {}
        }
        Ok(output)
    }

    fn render_json(&self) -> Result<String> {
        let costs = self.costs.as_ref().ok().and_then(Option::as_ref);
        let report = JsonBillingReport {
            schema: "cmd.gcp.billing",
            version: 1,
            project: PROJECT,
            period: self.period,
            total_cost: costs.map(|c| c.gross.json()),
            credits: costs.map(|c| c.credits.json()),
            net_cost: costs.map(|c| c.net.json()),
            error: self.costs.as_ref().err().map(String::as_str),
            live: self.live.as_ref().map(|result| match result {
                Ok(scan) => scan.json(),
                Err(error) => json!({"status": "error", "error": error}),
            }),
        };
        Ok(serde_json::to_string_pretty(&report)? + "\n")
    }
}

#[derive(Serialize)]
struct JsonBillingReport<'a> {
    schema: &'static str,
    version: u32,
    project: &'static str,
    period: BillingPeriod,
    total_cost: Option<JsonMoney>,
    credits: Option<JsonMoney>,
    net_cost: Option<JsonMoney>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    live: Option<Value>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmd::gcp::ACCOUNT;
    use wiremock::matchers::{header, method};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn period() -> BillingPeriod {
        BillingPeriod::current_month("2026-12-31".parse().unwrap()).unwrap()
    }

    fn client() -> Google {
        Google {
            http: reqwest::Client::new(),
            token: "personal".into(),
        }
    }

    #[tokio::test]
    async fn queries_only_personal_utc_usage_and_applies_signed_credits_once() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(header("authorization", "Bearer personal"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "jobComplete": true, "totalRows": "1",
                "rows": [{"f": [{"v":"USD"}, {"v":"12.305001"}, {"v":"-11.205001"}]}]
            })))
            .expect(1)
            .mount(&server)
            .await;
        let table = format!("{PROJECT}.billing.gcp_billing_export_v1_01F7A9_33C44E_F1CDD1");
        let config = Config::parse(Some(ACCOUNT), Some(PROJECT), Some(table.clone())).unwrap();
        let costs = query(&client(), &server.uri(), &config, period())
            .await
            .unwrap();
        let requests = server.received_requests().await.unwrap();
        let body: Value = requests[0].body_json().unwrap();
        assert_eq!(body["useLegacySql"], false);
        assert_eq!(body["jobCreationMode"], "JOB_CREATION_OPTIONAL");
        let sql = body["query"].as_str().unwrap();
        assert!(sql.contains(&format!("FROM `{table}`")));
        assert!(sql.contains("billing_account_id = '01F7A9-33C44E-F1CDD1'"));
        assert!(sql.contains("project.id = 'gen-lang-client-0828469940'"));
        assert!(sql.contains("usage_start_time >= TIMESTAMP('2026-12-01', 'UTC')"));
        assert!(sql.contains("usage_start_time < TIMESTAMP('2027-01-01', 'UTC')"));
        assert!(sql.contains("FROM UNNEST(credits)"));

        let report = BillingReport {
            period: period(),
            costs: Ok(costs),
            live: Some(Err("scan denied".into())),
        };
        let human = report.render().unwrap();
        assert!(human.contains("Period: 2026-12-01 through 2026-12-31 (UTC)"));
        assert!(human.contains(
            "Total cost: $12.30 USD\nCredits: $-11.20 USD\nBilled after credits: $1.10 USD"
        ));
        assert!(human.contains("Running now: unavailable: scan denied"));
        let data: Value = serde_json::from_str(&report.render_json().unwrap()).unwrap();
        assert_eq!(data["schema"], "cmd.gcp.billing");
        assert_eq!(data["version"], 1);
        assert_eq!(
            data["total_cost"],
            json!({"value": 12.305001, "currency": "USD"})
        );
        assert_eq!(data["credits"]["value"], json!(-11.205001));
        assert_eq!(data["net_cost"]["value"], json!(1.1));
        assert_eq!(data["live"]["status"], "error");
        assert!(matches!(report.into_outcome(), ProviderOutcome::Ok(_)));
    }

    #[tokio::test]
    async fn absent_export_is_not_zero_spend() {
        let config = Config::parse(Some(ACCOUNT), Some(PROJECT), None).unwrap();
        let error = query(&client(), "unused", &config, period())
            .await
            .unwrap_err();
        let report = BillingReport {
            period: period(),
            costs: Err(error.to_string()),
            live: None,
        };
        assert!(report
            .render()
            .unwrap()
            .contains("set CMD_GCP_BILLING_BQ_TABLE"));
        let data: Value = serde_json::from_str(&report.render_json().unwrap()).unwrap();
        assert!(data["total_cost"].is_null());
        assert!(data["error"].as_str().unwrap().contains("Billing export"));
        assert!(data.get("live").is_none());
        assert!(matches!(
            report.into_outcome(),
            ProviderOutcome::Error(_, None)
        ));
    }

    #[test]
    fn distinguishes_no_rows_from_incomplete_or_mixed_results() {
        let parse = |value| {
            serde_json::from_value::<QueryResponse>(value)
                .unwrap()
                .costs()
        };
        assert!(parse(json!({"jobComplete": true, "totalRows": "0"}))
            .unwrap()
            .is_none());
        assert!(parse(json!({"jobComplete": false})).is_err());
        assert!(parse(json!({"jobComplete": true, "totalRows": "1"})).is_err());
        let mixed = parse(json!({"jobComplete": true, "totalRows": "2", "rows": [
            {"f":[{"v":"USD"},{"v":"1"},{"v":"0"}]},
            {"f":[{"v":"EUR"},{"v":"2"},{"v":"0"}]}
        ]}))
        .unwrap_err();
        assert!(mixed.to_string().contains("mixed currencies"));
    }
}
