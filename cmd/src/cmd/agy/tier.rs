//! Antigravity's Gemini subscription tier, read through the agy CLI's ACP server and synced to
//! chat.account_plans
//!
//! `antigravity usage --json` reports quota buckets without the subscription tier, whereas
//! `antigravity acp --stdio` returns `_meta.antigravity.tier` (id and display name) in its
//! `session/new` reply using the same signed-in CLI home and making no model call. Prices live in
//! ClickHouse's `chat.plan_tiers` view so tier pricing has a single owner

use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, Write};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use chrono::Utc;
use eyre::{bail, eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::clickhouse::ClickHouse;
use super::quota::{self, Login};

/// How long an ACP handshake and `session/new` may take before giving up
const ACP_TIMEOUT: Duration = Duration::from_secs(30);

const LOOKUP_TIER: &str = "SELECT plan, monthly_usd, quota_weight
FROM chat.plan_tiers
WHERE provider = 'gemini' AND tier_id = {tier:String}
LIMIT 1
FORMAT TSV";

const LATEST_PLAN: &str = "SELECT plan
FROM chat.account_plans FINAL
WHERE account = {account:String}
ORDER BY since DESC
LIMIT 1
FORMAT TSV";

/// The subscription tier reported by `antigravity acp`'s `session/new`
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tier {
    pub id: String,
    pub name: String,
}

/// A priced plan resolved from `chat.plan_tiers`
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub name: String,
    pub monthly_usd: f64,
    pub quota_weight: f64,
}

/// Result of syncing the live Gemini tier against `chat.account_plans`
#[derive(Debug, Clone, PartialEq)]
pub enum SyncOutcome {
    /// A new row was appended to `chat.account_plans`
    Recorded {
        tier: Tier,
        plan: Plan,
        since: String,
    },
    /// The account's latest row already matches the detected tier
    Unchanged { tier: Tier, plan: Plan },
}

/// Parsed fields of a `session/new` JSON-RPC result
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SessionTier {
    pub session_id: Option<String>,
    pub tier: Tier,
}

/// Reads the current Gemini tier through `antigravity acp --stdio` and appends a row to
/// `chat.account_plans` at the current UTC hour when the mapped plan changed
pub fn sync(home: &Path, login: &Login, clickhouse: &ClickHouse) -> Result<SyncOutcome> {
    let tier = read(home, login)?;
    sync_tier(&login.account, tier, clickhouse)
}

pub(super) fn sync_tier(auth_id: &str, tier: Tier, clickhouse: &ClickHouse) -> Result<SyncOutcome> {
    let account = account_prefix(auth_id)?;
    let tier_row = clickhouse.select(LOOKUP_TIER, &[("tier", &tier.id)])?;
    let Some(plan) = parse_plan_row(&tier_row)? else {
        bail!(
            "unknown Gemini tier {:?} ({:?}); add it to chat.plan_tiers in schema.sql",
            tier.id,
            tier.name
        );
    };

    let latest_row = clickhouse.select(LATEST_PLAN, &[("account", &account)])?;
    let latest = latest_row.lines().find(|line| !line.is_empty());
    if latest == Some(plan.name.as_str()) {
        return Ok(SyncOutcome::Unchanged { tier, plan });
    }

    // match chat.quota_rates' hourly buckets so the current hour uses the new plan
    let since = Utc::now().format("%Y-%m-%d %H:00:00").to_string();
    let row = AccountPlanRow {
        account: &account,
        since: &since,
        plan: &plan.name,
        monthly_usd: plan.monthly_usd,
        quota_weight: plan.quota_weight,
    };
    let mut ndjson = serde_json::to_vec(&row)?;
    ndjson.push(b'\n');
    clickhouse.insert("account_plans", &ndjson)?;

    Ok(SyncOutcome::Recorded { tier, plan, since })
}

/// Reads the signed-in Google account's tier via `antigravity acp --stdio` without making any
/// model call, then deletes the empty session created by `session/new`
pub fn read(home: &Path, login: &Login) -> Result<Tier> {
    let binary = quota::cli_binary(home)?;
    let cli_home = quota::cli_home(home);
    quota::seed_login(login, &cli_home)?;

    let mut child = Command::new(&binary)
        .args(["acp", "--stdio"])
        .env("HOME", &cli_home)
        .current_dir(&cli_home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // agy writes its own logs under cli_home; discarding stderr avoids pipe deadlocks
        .stderr(Stdio::null())
        .spawn()
        .wrap_err_with(|| format!("spawning {} acp", binary.display()))?;

    let guard = ChildGuard(&mut child);
    let mut stdin = guard
        .0
        .stdin
        .take()
        .ok_or_else(|| eyre!("agy acp had no stdin"))?;
    let stdout = guard
        .0
        .stdout
        .take()
        .ok_or_else(|| eyre!("agy acp had no stdout"))?;

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            let Ok(line) = line else { break };
            if tx.send(line).is_err() {
                break;
            }
        }
    });

    let deadline = Instant::now() + ACP_TIMEOUT;
    send_rpc(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": { "protocolVersion": 1, "clientCapabilities": {} }
        }),
    )?;
    let init = recv_response(&rx, 1, deadline)?;
    check_rpc_error(&init, "initialize")?;

    send_rpc(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "session/new",
            "params": { "cwd": cli_home, "mcpServers": [] }
        }),
    )?;
    let session = recv_response(&rx, 2, deadline)?;
    let parsed = parse_session_new(&session)?;

    // stop the server before removing the empty session files it opened
    drop(stdin);
    drop(guard);
    if let Some(session_id) = &parsed.session_id {
        cleanup_session(&cli_home, session_id);
    }

    Ok(parsed.tier)
}

/// Extracts `<provider>-<hash>` from an `auth_id` such as `gemini-58e88b33-a@example.com.json`,
/// matching ClickHouse's `chat.account_plans.account` key
pub(super) fn account_prefix(auth_id: &str) -> Result<String> {
    let mut parts = auth_id.split('-');
    let (Some(provider), Some(hash)) = (parts.next(), parts.next()) else {
        bail!("auth_id {auth_id:?} does not begin with <provider>-<hash>");
    };
    if provider.is_empty() || hash.is_empty() {
        bail!("auth_id {auth_id:?} has an empty provider or hash");
    }
    Ok(format!("{provider}-{hash}"))
}

pub(super) fn parse_plan_row(tsv: &str) -> Result<Option<Plan>> {
    let Some(line) = tsv.lines().find(|line| !line.is_empty()) else {
        return Ok(None);
    };
    let mut fields = line.split('\t');
    let (Some(name), Some(monthly), Some(weight), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        bail!("ClickHouse answered {line:?} for a plan tier");
    };
    let monthly_usd: f64 = monthly
        .parse()
        .wrap_err_with(|| format!("parsing monthly_usd {monthly:?}"))?;
    let quota_weight: f64 = weight
        .parse()
        .wrap_err_with(|| format!("parsing quota_weight {weight:?}"))?;
    Ok(Some(Plan {
        name: name.to_owned(),
        monthly_usd,
        quota_weight,
    }))
}

/// Parses `_meta.antigravity.tier` and `sessionId` from an ACP `session/new` response
pub(super) fn parse_session_new(response: &Value) -> Result<SessionTier> {
    check_rpc_error(response, "session/new")?;

    #[derive(Deserialize)]
    struct ResultBody {
        #[serde(rename = "sessionId")]
        session_id: Option<String>,
        #[serde(rename = "_meta")]
        meta: Option<Meta>,
    }

    #[derive(Deserialize)]
    struct Meta {
        antigravity: Option<AntigravityMeta>,
    }

    #[derive(Deserialize)]
    struct AntigravityMeta {
        tier: Option<RawTier>,
    }

    #[derive(Deserialize)]
    struct RawTier {
        id: String,
        #[serde(default)]
        name: String,
    }

    let result = response
        .get("result")
        .ok_or_else(|| eyre!("agy acp session/new reply had no result"))?;
    let body: ResultBody =
        serde_json::from_value(result.clone()).wrap_err("reading agy acp session/new result")?;
    let tier = body
        .meta
        .and_then(|meta| meta.antigravity)
        .and_then(|agy| agy.tier)
        .ok_or_else(|| eyre!("agy acp session/new reply carried no _meta.antigravity.tier"))?;
    if tier.id.is_empty() {
        bail!("agy acp session/new reply carried an empty tier id");
    }

    Ok(SessionTier {
        session_id: body.session_id,
        tier: Tier {
            id: tier.id,
            name: tier.name,
        },
    })
}

fn send_rpc(stdin: &mut impl Write, message: &Value) -> Result<()> {
    serde_json::to_writer(&mut *stdin, message)?;
    stdin.write_all(b"\n")?;
    stdin.flush()?;
    Ok(())
}

fn recv_response(rx: &mpsc::Receiver<String>, id: u64, deadline: Instant) -> Result<Value> {
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(|| eyre!("timed out waiting for agy acp response {id}"))?;
        let line = rx
            .recv_timeout(remaining)
            .map_err(|_| eyre!("agy acp closed before answering request {id}"))?;
        let trimmed = line.trim();
        if !trimmed.starts_with('{') {
            continue;
        }
        let value: Value = serde_json::from_str(trimmed).wrap_err("parsing agy acp JSON")?;
        if value.get("id").and_then(Value::as_u64) == Some(id) {
            return Ok(value);
        }
    }
}

fn check_rpc_error(response: &Value, method: &str) -> Result<()> {
    if let Some(error) = response.get("error") {
        let message = error
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("unknown error");
        bail!("agy acp {method} failed: {message}");
    }
    Ok(())
}

/// Removes the empty conversation database and brain folder `session/new` wrote under `cli_home`
fn cleanup_session(cli_home: &Path, session_id: &str) {
    // guard against unexpected path separators before deleting under cli_home
    if session_id.is_empty()
        || session_id.contains('/')
        || session_id.contains('\\')
        || session_id == "."
        || session_id == ".."
    {
        return;
    }
    let root = cli_home.join(".gemini/antigravity-cli");
    for suffix in ["", "-wal", "-shm"] {
        let db = root
            .join("conversations")
            .join(format!("{session_id}.db{suffix}"));
        let _ = remove_if_present(&db);
    }
    let brain = root.join("brain").join(session_id);
    if brain.is_dir() {
        let _ = fs::remove_dir_all(&brain);
    }
}

fn remove_if_present(path: &Path) -> std::io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Kills and reaps the ACP subprocess on drop so errors never leave a stray server behind
struct ChildGuard<'a>(&'a mut Child);

impl Drop for ChildGuard<'_> {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[derive(Serialize)]
struct AccountPlanRow<'a> {
    account: &'a str,
    since: &'a str,
    plan: &'a str,
    monthly_usd: f64,
    quota_weight: f64,
}
