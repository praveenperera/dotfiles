//! Antigravity's Gemini limits, read through the agy CLI's `/usage` and stored in chat.quota
//!
//! agy talks to Google directly rather than through the CLI proxy, so the proxy never sees these
//! limits. Google supports reading them only through the CLI, so this runs the agy binary T3 Code
//! installed as `antigravity -p /usage --output-format json`, signed in as T3's Antigravity
//! provider is, and stores the command's structured reply whole as the proxy does for Claude and
//! Codex. `/usage` is a slash command, so it makes no model call

use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use eyre::{bail, eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::clickhouse::ClickHouse;
use super::conversation::account_id;

/// Where T3's provider keeps its login, under each provider directory
const T3_TOKEN: &str = "antigravity-acp/antigravity-oauth-token";

/// Where the agy CLI looks for its login under its home
const CLI_TOKEN: &str = ".gemini/antigravity-cli/antigravity-oauth-token";

/// How long one `/usage` may take; the CLI waits this long for a browser sign-in when the login
/// is gone, so it also bounds that
const PRINT_TIMEOUT: &str = "60s";

/// The Google account T3's Antigravity provider is signed in with
#[derive(Clone)]
pub struct Login {
    /// the account as chat.quota names it
    pub account: String,
    /// T3's token file, which the CLI's private home gets a copy of
    token_file: PathBuf,
}

impl Login {
    /// The newest login under T3's Antigravity provider data, since signing in again in T3 can
    /// leave an older provider directory behind
    pub fn find(home: &Path) -> Option<Self> {
        #[derive(Deserialize)]
        struct File {
            id_token_email: String,
        }

        let providers = home.join(".t3/userdata/providers/antigravity");
        let token_file = newest(fs::read_dir(providers).ok()?.filter_map(|entry| {
            let path = entry.ok()?.path().join(T3_TOKEN);
            let modified = fs::metadata(&path).ok()?.modified().ok()?;
            Some((modified, path))
        }))?;

        let file: File = serde_json::from_slice(&fs::read(&token_file).ok()?).ok()?;
        if file.id_token_email.is_empty() {
            return None;
        }

        Some(Self {
            account: account_id(&file.id_token_email),
            token_file,
        })
    }
}

/// One bucket of a `/usage` reply, such as gemini-weekly
#[derive(Deserialize)]
pub struct Bucket {
    pub id: String,
    /// left out, as protobuf JSON leaves out a zero, for a used-up bucket
    #[serde(default)]
    pub remaining_fraction: f64,
    /// the Unix epoch for a full bucket, which has no reset
    pub reset_time: DateTime<Utc>,
}

#[derive(Deserialize)]
struct Group {
    buckets: Vec<Bucket>,
}

/// What `/usage` reported, in the shape of the command's `data`
#[derive(Deserialize)]
pub struct Usage {
    groups: Vec<Group>,
}

impl Usage {
    pub(super) fn parse(data: &Value) -> Result<Self> {
        let usage: Self = serde_json::from_value(data.clone())
            .wrap_err("reading the buckets of agy's /usage reply")?;
        if usage.buckets().next().is_none() {
            bail!("agy's /usage named no buckets");
        }
        Ok(usage)
    }

    pub fn buckets(&self) -> impl Iterator<Item = &Bucket> {
        self.groups.iter().flat_map(|group| &group.buckets)
    }
}

/// The CLI's print-mode JSON, as far as this reads it
#[derive(Deserialize)]
struct PrintOutput {
    status: String,
    #[serde(default)]
    error: String,
    command: Option<SlashCommand>,
}

#[derive(Deserialize)]
struct SlashCommand {
    name: String,
    data: Value,
}

/// Reads the limits through the CLI and stores the reply in chat.quota. A failed run stores
/// nothing, since there is no reply to keep; the caller logs it
pub fn poll(home: &Path, login: &Login, clickhouse: &ClickHouse) -> Result<Usage> {
    let data = run_usage(home, login)?;
    let usage = Usage::parse(&data)?;

    let row = QuotaRow::new(login, "poll", 200, serde_json::to_string(&data)?);
    clickhouse.insert("quota", &row.ndjson()?)?;
    Ok(usage)
}

/// Runs `/usage` in a home of its own, so the CLI's settings, logs and conversations stay apart
/// from T3's and from a CLI signed in by hand, and returns the command's `data`
fn run_usage(home: &Path, login: &Login) -> Result<Value> {
    let binary = cli_binary(home)?;
    let cli_home = cli_home(home);
    seed_login(login, &cli_home)?;

    let output = Command::new(&binary)
        .args(["-p", "/usage", "--output-format", "json"])
        .args(["--print-timeout", PRINT_TIMEOUT])
        .env("HOME", &cli_home)
        .current_dir(&cli_home)
        // a missing login makes the CLI ask for a code on stdin; closed, it gives up at once
        .stdin(Stdio::null())
        .output()
        .wrap_err_with(|| format!("running {}", binary.display()))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    usage_data(&stdout).wrap_err_with(|| {
        let stderr = String::from_utf8_lossy(&output.stderr);
        format!(
            "agy /usage exited {}: {}",
            output.status,
            head(stderr.trim())
        )
    })
}

/// The `data` of the usage command in the CLI's print-mode output
pub(super) fn usage_data(stdout: &str) -> Result<Value> {
    // the JSON is the last line; a sign-in prompt can come before it
    let json = stdout.lines().rev().find(|line| line.starts_with('{'));
    let Some(json) = json else {
        bail!("agy /usage printed no JSON");
    };

    let printed: PrintOutput =
        serde_json::from_str(json).wrap_err("reading agy's print-mode JSON")?;
    if printed.status != "SUCCESS" {
        bail!("agy /usage answered {}: {}", printed.status, printed.error);
    }
    match printed.command {
        Some(command) if command.name == "usage" => Ok(command.data),
        _ => bail!("agy's reply to /usage carried no usage command"),
    }
}

/// The agy binary T3 Code installed most recently
fn cli_binary(home: &Path) -> Result<PathBuf> {
    let tools = home.join(".t3/tools/antigravity-acp");
    let platforms = fs::read_dir(&tools).wrap_err_with(|| {
        format!(
            "listing {}; is Antigravity installed in T3 Code?",
            tools.display()
        )
    })?;
    let binaries = platforms
        .filter_map(|platform| fs::read_dir(platform.ok()?.path().join("versions")).ok())
        .flatten()
        .filter_map(|version| {
            let path = version.ok()?.path().join("antigravity");
            let modified = fs::metadata(&path).ok()?.modified().ok()?;
            Some((modified, path))
        });
    newest(binaries).ok_or_else(|| eyre!("no agy binary under {}", tools.display()))
}

fn cli_home(home: &Path) -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/state"));
    base.join("agy-usage/home")
}

/// Copies T3's login into the CLI's home when it is missing there or T3's is newer, as after a new
/// sign-in in T3; otherwise the CLI keeps the copy it refreshed itself
fn seed_login(login: &Login, cli_home: &Path) -> Result<()> {
    let target = cli_home.join(CLI_TOKEN);
    let modified = |path: &Path| fs::metadata(path).and_then(|meta| meta.modified());
    let stale = match modified(&target) {
        Ok(ours) => modified(&login.token_file).is_ok_and(|theirs| theirs > ours),
        Err(error) if error.kind() == ErrorKind::NotFound => true,
        Err(error) => return Err(error).wrap_err_with(|| format!("reading {}", target.display())),
    };
    if !stale {
        return Ok(());
    }

    let dir = target.parent().expect("the token path has a directory");
    fs::create_dir_all(dir).wrap_err_with(|| format!("creating {}", dir.display()))?;
    let token = fs::read(&login.token_file)
        .wrap_err_with(|| format!("reading {}", login.token_file.display()))?;
    // the login is a refresh token, so only this user may read the copy
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&target)
        .and_then(|mut file| file.write_all(&token))
        .wrap_err_with(|| format!("copying T3's Antigravity login to {}", target.display()))
}

fn newest(paths: impl Iterator<Item = (SystemTime, PathBuf)>) -> Option<PathBuf> {
    paths
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path)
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

fn head(text: &str) -> &str {
    let end = text
        .char_indices()
        .nth(300)
        .map_or(text.len(), |(index, _)| index);
    &text[..end]
}

/// Runs one poll for `cmd agy quota`
pub fn poll_once(home: &Path, clickhouse: &ClickHouse) -> Result<(Login, Usage)> {
    let login = Login::find(home).ok_or_else(|| {
        eyre!("no Antigravity login under ~/.t3/userdata/providers/antigravity; sign in to Antigravity in T3 Code")
    })?;
    let usage = poll(home, &login, clickhouse)?;
    Ok((login, usage))
}
