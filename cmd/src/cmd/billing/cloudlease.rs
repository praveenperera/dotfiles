//! Live spend of cloudlease machines, from the machines Worker's operator spend report
//!
//! cloudlease counts each run's machines at their class price from create until they are
//! confirmed gone, so its figures lead the providers' own billing by hours and include
//! machines that already shut down. They overlap billed cost, so they never join the grand
//! total, and a failure to read them never fails the billing report.

use std::env;
use std::time::Duration;

use chrono::{DateTime, Datelike, SecondsFormat, TimeZone, Utc};
use eyre::{eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};

use super::{JsonMoney, Money};

/// The machines Worker's base URL, when not the deployed one
pub(crate) const URL_ENV_VAR: &str = "CMD_CLOUDLEASE_URL";
/// The read-only operator token of `GET /v1/spend`
pub(crate) const TOKEN_ENV_VAR: &str = "CMD_CLOUDLEASE_OPERATOR_TOKEN";
const DEFAULT_URL: &str = "https://cloudlease-machines.avencera.workers.dev";
// the Worker asks each run object for at most 5 seconds, six at a time
const REQUEST_TIMEOUT: Duration = Duration::from_secs(60);

/// A provider cloudlease creates machines on
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum CloudleaseProvider {
    Aws,
    DigitalOcean,
    Gcp,
    PhoenixNap,
    Latitude,
    /// A provider this `cmd` predates, kept so its spend still shows
    #[serde(untagged)]
    Other(String),
}

impl CloudleaseProvider {
    fn parse(name: &str) -> Self {
        match name {
            "aws" => Self::Aws,
            "digitalocean" => Self::DigitalOcean,
            "gcp" => Self::Gcp,
            "phoenixnap" => Self::PhoenixNap,
            "latitude" => Self::Latitude,
            other => Self::Other(other.to_string()),
        }
    }

    fn label(&self) -> &str {
        match self {
            Self::Aws => "AWS",
            Self::DigitalOcean => "DigitalOcean",
            Self::Gcp => "GCP",
            Self::PhoenixNap => "phoenixNAP",
            Self::Latitude => "Latitude.sh",
            Self::Other(name) => name,
        }
    }
}

/// One provider's cloudlease spend this month
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CloudleaseSpend {
    pub(crate) provider: CloudleaseProvider,
    /// What the answered runs' machines accrued this month
    pub(crate) accrued: Money,
    /// What their machines that may still exist cost per hour now
    pub(crate) hourly: Money,
    pub(crate) runs: usize,
    /// Runs whose objects did not answer, which the costs leave out
    pub(crate) unanswered: usize,
}

impl CloudleaseSpend {
    /// Zero spend, for a provider with no run this month
    fn none(provider: CloudleaseProvider) -> Self {
        Self {
            provider,
            accrued: Money::zero("USD"),
            hourly: Money::zero("USD"),
            runs: 0,
            unanswered: 0,
        }
    }

    pub(crate) fn summary_line(&self) -> String {
        let mut line = format!("{}, {}/hour now", self.accrued, self.hourly);
        if self.unanswered > 0 {
            line.push_str(&format!(
                " ({} run{} did not answer; costs are low)",
                self.unanswered,
                if self.unanswered == 1 { "" } else { "s" }
            ));
        }

        line
    }

    fn json(&self) -> JsonCloudleaseSpend {
        JsonCloudleaseSpend {
            provider: self.provider.clone(),
            month_cost: self.accrued.json(),
            hourly_cost: self.hourly.json(),
            runs: self.runs,
            unanswered: self.unanswered,
            complete: self.unanswered == 0,
        }
    }
}

/// The spend report for the current UTC month, by provider
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CloudleaseReport {
    pub(crate) since: DateTime<Utc>,
    providers: Vec<CloudleaseSpend>,
}

impl CloudleaseReport {
    /// The provider's spend, zero when it had no run this month
    pub(crate) fn spend(&self, provider: CloudleaseProvider) -> CloudleaseSpend {
        self.providers
            .iter()
            .find(|spend| spend.provider == provider)
            .cloned()
            .unwrap_or_else(|| CloudleaseSpend::none(provider))
    }

    /// Providers that the overview has no billed section for
    pub(crate) fn unbilled(&self) -> impl Iterator<Item = &CloudleaseSpend> {
        self.providers.iter().filter(|spend| {
            !matches!(
                spend.provider,
                CloudleaseProvider::Aws
                    | CloudleaseProvider::DigitalOcean
                    | CloudleaseProvider::Gcp
            )
        })
    }
}

/// The cloudlease source's result; its failure never fails the billing report
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CloudleaseOutcome {
    Ok(CloudleaseReport),
    Error(String),
}

impl CloudleaseOutcome {
    pub(crate) fn json(&self) -> JsonCloudleaseOutcome {
        match self {
            Self::Ok(report) => JsonCloudleaseOutcome::Ok {
                since: report.since.to_rfc3339_opts(SecondsFormat::Secs, true),
                complete: report.providers.iter().all(|spend| spend.unanswered == 0),
                providers: report.providers.iter().map(CloudleaseSpend::json).collect(),
            },
            Self::Error(error) => JsonCloudleaseOutcome::Error {
                error: error.clone(),
            },
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub(crate) enum JsonCloudleaseOutcome {
    Ok {
        since: String,
        complete: bool,
        providers: Vec<JsonCloudleaseSpend>,
    },
    Error {
        error: String,
    },
}

#[derive(Debug, Serialize)]
pub(crate) struct JsonCloudleaseSpend {
    provider: CloudleaseProvider,
    month_cost: JsonMoney,
    hourly_cost: JsonMoney,
    runs: usize,
    unanswered: usize,
    complete: bool,
}

#[derive(Debug, Deserialize)]
struct WireReport {
    providers: Vec<WireProvider>,
}

#[derive(Debug, Deserialize)]
struct WireProvider {
    provider: String,
    accrued_usd: String,
    per_hour_usd: String,
    runs: usize,
    unanswered: usize,
}

#[derive(Debug, Deserialize)]
struct WireError {
    error: WireErrorBody,
}

#[derive(Debug, Deserialize)]
struct WireErrorBody {
    code: String,
    message: String,
}

/// Reads this month's cloudlease spend with the token and URL from the environment
pub(crate) async fn load(now: DateTime<Utc>) -> CloudleaseOutcome {
    load_from(
        env::var(URL_ENV_VAR).ok(),
        env::var(TOKEN_ENV_VAR).ok(),
        now,
    )
    .await
}

pub(super) async fn load_from(
    url: Option<String>,
    token: Option<String>,
    now: DateTime<Utc>,
) -> CloudleaseOutcome {
    let result = async {
        let token = token
            .filter(|token| !token.trim().is_empty())
            .ok_or_else(|| eyre!("set {TOKEN_ENV_VAR}"))?;
        let url = url
            .filter(|url| !url.trim().is_empty())
            .unwrap_or_else(|| DEFAULT_URL.to_string());

        fetch(&url, token.trim(), month_start(now)?).await
    }
    .await;

    match result {
        Ok(report) => CloudleaseOutcome::Ok(report),
        Err(error) => CloudleaseOutcome::Error(format!("{error:#}")),
    }
}

fn month_start(now: DateTime<Utc>) -> Result<DateTime<Utc>> {
    Utc.with_ymd_and_hms(now.year(), now.month(), 1, 0, 0, 0)
        .single()
        .ok_or_else(|| eyre!("calculate the start of the UTC month"))
}

async fn fetch(base_url: &str, token: &str, since: DateTime<Utc>) -> Result<CloudleaseReport> {
    let client = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()
        .wrap_err("build the cloudlease HTTP client")?;
    let url = reqwest::Url::parse_with_params(
        &format!("{}/v1/spend", base_url.trim_end_matches('/')),
        [("since", since.to_rfc3339_opts(SecondsFormat::Secs, true))],
    )
    .wrap_err_with(|| format!("{URL_ENV_VAR} is not a URL"))?;
    let response = client
        .get(url)
        .bearer_auth(token)
        .send()
        .await
        .wrap_err("request the cloudlease spend report")?;
    let status = response.status();
    let body = response
        .text()
        .await
        .wrap_err("read the cloudlease spend report")?;
    if !status.is_success() {
        let detail = serde_json::from_str::<WireError>(&body)
            .map(|error| format!("{}: {}", error.error.code, error.error.message))
            .unwrap_or_else(|_| body.chars().take(200).collect());
        return Err(eyre!("cloudlease answered HTTP {status}: {detail}"));
    }

    let wire: WireReport =
        serde_json::from_str(&body).wrap_err("parse the cloudlease spend report")?;
    let mut providers = wire
        .providers
        .into_iter()
        .map(|provider| {
            let context = format!("cloudlease {} spend", provider.provider);
            Ok(CloudleaseSpend {
                provider: CloudleaseProvider::parse(&provider.provider),
                accrued: Money::new(&provider.accrued_usd, "USD", &context)?,
                hourly: Money::new(&provider.per_hour_usd, "USD", &context)?,
                runs: provider.runs,
                unanswered: provider.unanswered,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    providers.sort_by(|left, right| left.provider.cmp(&right.provider));

    Ok(CloudleaseReport { since, providers })
}

impl CloudleaseSpend {
    /// The provider name as a reader knows it
    pub(crate) fn label(&self) -> &str {
        self.provider.label()
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::{load_from, CloudleaseOutcome, CloudleaseProvider};

    #[tokio::test]
    async fn reads_this_months_spend_per_provider_with_the_operator_token() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/spend"))
            .and(query_param("since", "2026-12-01T00:00:00Z"))
            .and(header("authorization", "Bearer operator-secret"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "since": "2026-12-01T00:00:00Z",
                "until": "2026-12-02T18:00:00Z",
                "complete": false,
                "providers": [
                    {"provider": "aws", "accrued_usd": "6.420000", "per_hour_usd": "3.210000",
                     "runs": 3, "unanswered": 1, "complete": false},
                    {"provider": "gcp", "accrued_usd": "1.20", "per_hour_usd": "0.60",
                     "runs": 1, "unanswered": 0, "complete": true},
                    {"provider": "phoenixnap", "accrued_usd": "0.410000", "per_hour_usd": "0.000000",
                     "runs": 1, "unanswered": 0, "complete": true}
                ],
                "runs": [],
                "unanswered": []
            })))
            .expect(1)
            .mount(&server)
            .await;

        let now = Utc.with_ymd_and_hms(2026, 12, 2, 18, 0, 0).unwrap();
        let outcome = load_from(Some(server.uri()), Some("operator-secret\n".into()), now).await;

        let CloudleaseOutcome::Ok(report) = outcome else {
            panic!("expected a report, got {outcome:?}");
        };
        assert_eq!(
            report.spend(CloudleaseProvider::Aws).summary_line(),
            "$6.42 USD, $3.21 USD/hour now (1 run did not answer; costs are low)"
        );
        assert_eq!(
            report
                .spend(CloudleaseProvider::DigitalOcean)
                .summary_line(),
            "$0.00 USD, $0.00 USD/hour now"
        );
        let gcp = report.spend(CloudleaseProvider::Gcp);
        assert_eq!(gcp.label(), "GCP");
        assert_eq!(gcp.summary_line(), "$1.20 USD, $0.60 USD/hour now");
        let unbilled: Vec<_> = report
            .unbilled()
            .map(|spend| format!("{}: {}", spend.label(), spend.summary_line()))
            .collect();
        assert_eq!(unbilled, ["phoenixNAP: $0.41 USD, $0.00 USD/hour now"]);
    }

    #[tokio::test]
    async fn reports_a_refused_token_or_a_missing_one_as_an_error() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/spend"))
            .respond_with(ResponseTemplate::new(403).set_body_json(serde_json::json!({
                "error": {"code": "forbidden", "message": "the spend report needs the operator token",
                          "retryable": false}
            })))
            .mount(&server)
            .await;
        let now = Utc.with_ymd_and_hms(2026, 12, 2, 18, 0, 0).unwrap();

        assert_eq!(
            load_from(Some(server.uri()), Some("client".into()), now).await,
            CloudleaseOutcome::Error(
                "cloudlease answered HTTP 403 Forbidden: forbidden: the spend report needs the \
                 operator token"
                    .into()
            )
        );
        assert_eq!(
            load_from(Some(server.uri()), None, now).await,
            CloudleaseOutcome::Error("set CMD_CLOUDLEASE_OPERATOR_TOKEN".into())
        );
    }
}
