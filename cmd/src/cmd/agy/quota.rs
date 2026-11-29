//! Antigravity's Gemini limits, read the way agy reads them and stored in chat.quota
//!
//! agy talks to Google directly rather than through the CLI proxy, so the proxy never sees these
//! limits. This asks Antigravity's `retrieveUserQuotaSummary` with the Google account T3 Code's
//! Antigravity provider signs in with, minting its own access token from that login's refresh
//! token, and stores each reply whole as the proxy does for Claude and Codex. The token and the
//! account's Cloud Code project stay in memory, so nothing secret is written to disk

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Utc};
use eyre::{bail, eyre, Result, WrapErr};
use reqwest::header::{AUTHORIZATION, CONTENT_TYPE, USER_AGENT};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::clickhouse::ClickHouse;
use super::conversation::account_id;
use crate::runtime::current_thread_runtime;

const API: &str = "https://daily-cloudcode-pa.googleapis.com/v1internal";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";

/// Antigravity's installed-app OAuth client, public by design and the same one the CLI proxy's
/// Antigravity login uses (internal/auth/antigravity/constants.go in the fork); Google only lets a
/// refresh token be spent by the client it was issued to
const CLIENT_ID: &str = "1071006060591-tmhssin2h21lcre235vtolojh4g403ep.apps.googleusercontent.com";
const CLIENT_SECRET: &str = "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";

/// The agy version to name when T3 hasn't recorded the one it installed
const FALLBACK_VERSION: &str = "1.5.18";

/// A token with less than this left is refreshed before use
const TOKEN_MARGIN: Duration = Duration::from_secs(300);

/// The Google account T3's Antigravity provider is signed in with
#[derive(Clone)]
pub struct Login {
    /// the account as chat.quota names it
    pub account: String,
    refresh_token: String,
}

impl Login {
    /// The newest login under T3's Antigravity provider data, since signing in again in T3 can
    /// leave an older provider directory behind
    pub fn find(home: &Path) -> Option<Self> {
        #[derive(Deserialize)]
        struct File {
            id_token_email: String,
            token: Token,
        }

        #[derive(Deserialize)]
        struct Token {
            refresh_token: String,
        }

        let providers = home.join(".t3/userdata/providers/antigravity");
        let newest = fs::read_dir(providers)
            .ok()?
            .filter_map(|entry| {
                let path = entry
                    .ok()?
                    .path()
                    .join("antigravity-acp/antigravity-oauth-token");
                let modified = fs::metadata(&path).ok()?.modified().ok()?;
                Some((modified, path))
            })
            .max_by_key(|(modified, _)| *modified)?
            .1;

        let file: File = serde_json::from_slice(&fs::read(newest).ok()?).ok()?;
        if file.id_token_email.is_empty() || file.token.refresh_token.is_empty() {
            return None;
        }

        Some(Self {
            account: account_id(&file.id_token_email),
            refresh_token: file.token.refresh_token,
        })
    }
}

/// What one poll got back
pub struct Reply {
    pub account: String,
    /// Google's HTTP status
    pub status: StatusCode,
}

impl Reply {
    pub fn ok(&self) -> bool {
        self.status == StatusCode::OK
    }
}

struct AccessToken {
    account: String,
    token: String,
    expires: Instant,
}

/// Reads Antigravity's limits, keeping the access token and project between polls
pub struct Quota {
    home: PathBuf,
    // reqwest pools connections on the runtime that opened them, so every call uses this one
    runtime: tokio::runtime::Runtime,
    client: Client,
    access: Option<AccessToken>,
    /// the account's Cloud Code project, which only changes with a new sign-in
    project: Option<(String, String)>,
}

impl Quota {
    pub fn new(home: &Path) -> Result<Self> {
        let client = Client::builder().timeout(Duration::from_secs(30)).build()?;
        Ok(Self {
            home: home.to_owned(),
            runtime: current_thread_runtime()?,
            client,
            access: None,
            project: None,
        })
    }

    /// Asks for the limits and stores the reply in chat.quota whatever its status, as the proxy
    /// does, so a refused poll shows in the history too
    pub fn poll(&mut self, login: &Login, clickhouse: &ClickHouse) -> Result<Reply> {
        let token = self.access_token(login)?;
        let project = self.project(login, &token)?;
        let body = serde_json::json!({ "project": project });
        let (status, text) = self.call("retrieveUserQuotaSummary", &token, &body)?;

        match status {
            StatusCode::OK => {}
            // a token Google stopped taking before its expiry, or a project it no longer knows: the
            // next poll looks them up again
            StatusCode::UNAUTHORIZED => self.access = None,
            StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => self.project = None,
            _ => {}
        }

        if status != StatusCode::OK {
            eprintln!(
                "agy quota: retrieveUserQuotaSummary answered {status}: {}",
                text_head(&text)
            );
        }

        if !text.is_empty() {
            let row = QuotaRow::new(login, "poll", status.as_u16(), text);
            clickhouse.insert("quota", &row.ndjson()?)?;
        }

        Ok(Reply {
            account: login.account.clone(),
            status,
        })
    }

    /// An access token with at least [`TOKEN_MARGIN`] left, refreshing the one in memory when it
    /// runs low or belongs to another account
    fn access_token(&mut self, login: &Login) -> Result<String> {
        if let Some(access) = &self.access {
            if access.account == login.account && access.expires > Instant::now() + TOKEN_MARGIN {
                return Ok(access.token.clone());
            }
        }

        #[derive(Deserialize)]
        struct Refreshed {
            access_token: Option<String>,
            expires_in: Option<u64>,
            error: Option<String>,
            error_description: Option<String>,
        }

        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("grant_type", "refresh_token")
            .append_pair("client_id", CLIENT_ID)
            .append_pair("client_secret", CLIENT_SECRET)
            .append_pair("refresh_token", &login.refresh_token)
            .finish();
        let request = self
            .client
            .post(TOKEN_URL)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(form);
        let text = self
            .runtime
            .block_on(async { request.send().await?.text().await })
            .wrap_err("refreshing the Antigravity access token")?;

        let refreshed: Refreshed =
            serde_json::from_str(&text).wrap_err("reading Google's token reply")?;
        let Some(token) = refreshed.access_token else {
            // invalid_grant means the login was revoked or expired; T3 needs a new sign-in
            let reason = [refreshed.error, refreshed.error_description]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(": ");
            bail!("token refresh failed: {reason}; sign in to Antigravity in T3 Code again");
        };

        let lifetime = Duration::from_secs(refreshed.expires_in.unwrap_or(3600));
        self.access = Some(AccessToken {
            account: login.account.clone(),
            token: token.clone(),
            expires: Instant::now() + lifetime,
        });
        Ok(token)
    }

    fn project(&mut self, login: &Login, token: &str) -> Result<String> {
        if let Some((account, project)) = &self.project {
            if *account == login.account {
                return Ok(project.clone());
            }
        }

        let body = serde_json::json!({ "metadata": { "ideType": "ANTIGRAVITY" } });
        let (status, text) = self.call("loadCodeAssist", token, &body)?;
        if status == StatusCode::UNAUTHORIZED {
            // a token Google stopped taking before its expiry; the next poll mints another
            self.access = None;
        }
        if status != StatusCode::OK {
            bail!("loadCodeAssist answered {status}: {}", text_head(&text));
        }

        // the project is a bare id, or an object with one, depending on the tier
        let reply: Value = serde_json::from_str(&text).wrap_err("reading loadCodeAssist")?;
        let project = match &reply["cloudaicompanionProject"] {
            Value::String(id) => id.clone(),
            Value::Object(object) => object
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            _ => String::new(),
        };
        if project.is_empty() {
            bail!("loadCodeAssist named no project");
        }

        self.project = Some((login.account.clone(), project.clone()));
        Ok(project)
    }

    fn call(&self, method: &str, token: &str, body: &Value) -> Result<(StatusCode, String)> {
        let request = self
            .client
            .post(format!("{API}:{method}"))
            .header(AUTHORIZATION, format!("Bearer {token}"))
            .header(USER_AGENT, user_agent(&self.home))
            .json(body);

        let (status, text) = self
            .runtime
            .block_on(async {
                let response = request.send().await?;
                let status = response.status();
                Ok::<_, reqwest::Error>((status, response.text().await.unwrap_or_default()))
            })
            .wrap_err_with(|| format!("calling {method}"))?;

        Ok((status, text))
    }
}

/// Records that the watcher saw no agy call since the account's last poll, so that poll's reply
/// still holds; usage-pull carries the poll forward to it so the page doesn't call it stale
pub fn heartbeat(login: &Login, clickhouse: &ClickHouse) -> Result<()> {
    let row = QuotaRow::new(login, "idle", 0, String::new());
    clickhouse.insert("quota", &row.ndjson()?)
}

#[derive(Serialize)]
struct QuotaRow {
    ts: String,
    provider: &'static str,
    auth_id: String,
    source: &'static str,
    status_code: u16,
    body: String,
}

impl QuotaRow {
    fn new(login: &Login, source: &'static str, status_code: u16, body: String) -> Self {
        let now: DateTime<Utc> = SystemTime::now().into();
        Self {
            ts: now.format("%Y-%m-%d %H:%M:%S%.3f").to_string(),
            provider: "gemini",
            auth_id: login.account.clone(),
            source,
            status_code,
            body,
        }
    }

    fn ndjson(&self) -> Result<Vec<u8>> {
        let mut line = serde_json::to_vec(self)?;
        line.push(b'\n');
        Ok(line)
    }
}

/// Google answers retrieveUserQuotaSummary with the Gemini group only for a client that names
/// itself as the Antigravity CLI; any other User-Agent gets just the Claude and GPT group. The
/// version follows the agy T3 last installed
fn user_agent(home: &Path) -> String {
    let version = fs::read(home.join(".t3/caches/antigravity.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|cache| cache["version"].as_str().map(str::to_owned))
        .unwrap_or_else(|| FALLBACK_VERSION.to_owned());

    let os = match std::env::consts::OS {
        "macos" => "darwin",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        other => other,
    };
    format!("antigravity/cli/{version} ({os}; {arch})")
}

fn text_head(text: &str) -> &str {
    let end = text
        .char_indices()
        .nth(300)
        .map_or(text.len(), |(index, _)| index);
    text[..end].trim()
}

/// Runs one poll for `cmd agy quota`
pub fn poll_once(home: &Path, clickhouse: &ClickHouse) -> Result<Reply> {
    let login = Login::find(home).ok_or_else(|| {
        eyre!("no Antigravity login under ~/.t3/userdata/providers/antigravity; sign in to Antigravity in T3 Code")
    })?;
    Quota::new(home)?.poll(&login, clickhouse)
}
