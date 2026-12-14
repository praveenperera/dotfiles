//! Personal Google Cloud billing, independent of the active `cmd gcloud` configuration

use std::env;
use std::time::Duration;

use eyre::{ensure, eyre, Result, WrapErr};
use reqwest::{Client, RequestBuilder};
use serde::{de::DeserializeOwned, Deserialize};
use tokio::process::Command;
use tokio::time::timeout;

mod billing;
mod live;

pub use billing::BillingArgs;
pub(crate) use billing::{run as run_billing, summary as billing_summary};

const ACCOUNT: &str = "ppraveen25@gmail.com";
const PROJECT: &str = "gen-lang-client-0828469940";
const BILLING_ACCOUNT: &str = "01F7A9-33C44E-F1CDD1";
const TABLE_ENV: &str = "CMD_GCP_BILLING_BQ_TABLE";
const USERINFO: &str = "https://www.googleapis.com/oauth2/v2/userinfo";

struct Config {
    table: Option<String>,
}

impl Config {
    fn load() -> Result<Self> {
        Self::parse(
            env::var("CMD_GCP_BILLING_ACCOUNT_EMAIL").ok().as_deref(),
            env::var("CMD_GCP_PROJECT").ok().as_deref(),
            env::var(TABLE_ENV).ok(),
        )
    }

    fn parse(account: Option<&str>, project: Option<&str>, table: Option<String>) -> Result<Self> {
        ensure!(
            account == Some(ACCOUNT) && project == Some(PROJECT),
            "GCP billing requires CMD_GCP_BILLING_ACCOUNT_EMAIL={ACCOUNT} and CMD_GCP_PROJECT={PROJECT}; refusing other accounts or projects"
        );
        let table = table.filter(|name| !name.is_empty());
        if let Some(name) = &table {
            // identifiers cannot be query parameters; only admit this account's export tables
            let suffix = BILLING_ACCOUNT.replace('-', "_");
            let parts = name.split('.').collect::<Vec<_>>();
            ensure!(
                matches!(parts.as_slice(), [PROJECT, dataset, id]
                    if !dataset.is_empty()
                    && dataset.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    && (*id == format!("gcp_billing_export_v1_{suffix}")
                        || *id == format!("gcp_billing_export_resource_v1_{suffix}"))),
                "set {TABLE_ENV} to {PROJECT}.DATASET.gcp_billing_export_v1_{suffix} (standard or detailed export)"
            );
        }
        Ok(Self { table })
    }

    async fn authenticate(&self) -> Result<Google> {
        let mut command = Command::new("gcloud");
        command
            .args(["auth", "print-access-token", "--quiet"])
            .arg(format!("--account={ACCOUNT}"))
            .arg(format!("--project={PROJECT}"))
            .env_remove("CLOUDSDK_AUTH_ACCESS_TOKEN")
            .env_remove("CLOUDSDK_AUTH_ACCESS_TOKEN_FILE")
            .env_remove("CLOUDSDK_AUTH_CREDENTIAL_FILE_OVERRIDE")
            .env_remove("CLOUDSDK_AUTH_IMPERSONATE_SERVICE_ACCOUNT")
            .kill_on_drop(true);
        let http = Client::builder()
            .timeout(Duration::from_secs(45))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        // reuse the public TLS connection without delaying login or sending credentials
        let login = command.output();
        tokio::pin!(login);
        let output = timeout(Duration::from_secs(30), async {
            tokio::select! {
                output = &mut login => output,
                _ = http.head("https://www.googleapis.com/oauth2/v3/certs").send() => login.await,
            }
        })
        .await
        .wrap_err("gcloud authentication timed out")?
        .wrap_err("run gcloud; install the Google Cloud CLI")?;
        let token = String::from_utf8(output.stdout).wrap_err("invalid gcloud token output")?;
        ensure!(
            output.status.success() && !token.trim().is_empty(),
            "cannot authenticate {ACCOUNT}; run `gcloud auth login {ACCOUNT} --no-activate`"
        );
        Google::verify(http, token.trim(), USERINFO).await
    }
}

struct Google {
    http: Client,
    token: String,
}

impl Google {
    async fn verify(http: Client, token: &str, url: &str) -> Result<Self> {
        #[derive(Deserialize)]
        struct Identity {
            email: String,
            verified_email: bool,
        }
        let google = Self {
            http,
            token: token.to_owned(),
        };
        // even a credential override in the active gcloud config must not select a work identity
        let identity: Identity = google
            .send(google.http.get(url))
            .await
            .wrap_err_with(|| format!("verify gcloud login for {ACCOUNT}"))?;
        ensure!(
            identity.verified_email && identity.email == ACCOUNT,
            "gcloud token is not for {ACCOUNT}; refusing GCP billing and Compute Engine access"
        );
        Ok(google)
    }

    async fn send<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<T> {
        #[derive(Deserialize)]
        struct GoogleError {
            error: Message,
        }
        #[derive(Deserialize)]
        struct Message {
            message: String,
        }
        let response = request.bearer_auth(&self.token).send().await?;
        let status = response.status();
        if !status.is_success() {
            let message = response
                .json::<GoogleError>()
                .await
                .map(|e| e.error.message)
                .unwrap_or_default();
            return Err(eyre!("Google returned HTTP {status}: {message}"));
        }
        Ok(response.json().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, Google, ACCOUNT, PROJECT};
    use wiremock::matchers::{header, method};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn rejects_ambient_or_work_configuration_and_foreign_tables() {
        assert!(Config::parse(None, None, None).is_err());
        assert!(Config::parse(Some("work@example.com"), Some(PROJECT), None).is_err());
        assert!(Config::parse(Some(ACCOUNT), Some("work-project"), None).is_err());
        assert!(Config::parse(Some(ACCOUNT), Some(PROJECT), None)
            .unwrap()
            .table
            .is_none());
        for table in [
            "work.dataset.gcp_billing_export_v1_01F7A9_33C44E_F1CDD1",
            "gen-lang-client-0828469940.dataset.gcp_billing_export_v1_OTHER",
            "gen-lang-client-0828469940.bad` --.gcp_billing_export_v1_01F7A9_33C44E_F1CDD1",
        ] {
            assert!(Config::parse(Some(ACCOUNT), Some(PROJECT), Some(table.into())).is_err());
        }
    }

    #[tokio::test]
    async fn checks_the_actual_token_owner_before_any_data_request() {
        let server = MockServer::start().await;
        for (token, email, verified, allowed) in [
            ("work", "work@example.com", true, false),
            ("unverified", ACCOUNT, false, false),
            ("personal", ACCOUNT, true, true),
        ] {
            Mock::given(method("GET"))
                .and(header("authorization", format!("Bearer {token}")))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "email": email, "verified_email": verified
                })))
                .expect(1)
                .mount(&server)
                .await;
            assert_eq!(
                Google::verify(reqwest::Client::new(), token, &server.uri())
                    .await
                    .is_ok(),
                allowed
            );
        }
    }
}
