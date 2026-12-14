//! `cmd usage daemon --agy`: import conversations and read the Gemini limits while agy is busy
//!
//! T3 keeps Antigravity's ACP server running for hours between turns, so a running process says
//! little; a write to a conversation database is what marks agy busy. While it is busy, changed
//! conversations upload every 2 minutes and the limits are read every 2 minutes, and it stays busy
//! for 10 minutes after the last write, so the last poll comes after the session's use has
//! landed. Each read runs `agy usage`. While idle nothing reaches Google: every 15
//! minutes the watcher records a heartbeat instead, but only when the account's newest stored
//! call is older than its newest good poll, so a heartbeat always means that poll still holds.
//! When calls came after it, as when a session's last poll failed or the watcher restarted
//! before it, it polls once instead

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use chrono::{DateTime, Local, Utc};
use eyre::{bail, Result};

use super::clickhouse::ClickHouse;
use super::quota::{self, Login};
use super::rows::Recorder;
use super::state::{Fingerprint, State};
use super::tier;
use super::{
    default_dirs, default_state_path, import_changed, listable_conversation_files, Sink, Stored,
};

const SCAN_EVERY: Duration = Duration::from_secs(15);
/// How long agy counts as busy after its last write
const BUSY_FOR: Duration = Duration::from_secs(10 * 60);
const POLL_EVERY: Duration = Duration::from_secs(2 * 60);
const IMPORT_EVERY: Duration = Duration::from_secs(2 * 60);
const HEARTBEAT_EVERY: Duration = Duration::from_secs(15 * 60);
/// How often a database that couldn't be read is tried again once agy is idle
const IDLE_RETRY_EVERY: Duration = Duration::from_secs(15 * 60);
/// How often the subscription tier is checked while agy is busy
const TIER_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// A weekly reset moving forward past this threshold signals a fresh week or a mid-week upgrade
const RESET_JUMP_SECS: i64 = 3600;

/// Whether the account's newest stored call came before its newest poll that read Gemini's weekly
/// bucket, or there is no call at all, so there is nothing for a poll to catch up on
const POLL_HOLDS: &str = "WITH
    (SELECT maxOrNull(ts) FROM chat.gemini_quota
     WHERE auth_id = {account:String} AND window = 'gemini-weekly') AS polled,
    (SELECT maxOrNull(ts) FROM chat.requests
     WHERE source = 'antigravity' AND auth_id = {account:String}) AS called
SELECT called IS NULL OR ifNull(polled > called, false)
FORMAT TSV";

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum Collection {
    /// Import conversations without reading Gemini limits
    ImportOnly,
    /// Import conversations and collect quota for the local T3 login
    Full,
}

/// Collect local conversations and the configured account data
pub fn run(home: &Path, clickhouse: &ClickHouse, collection: Collection) -> Result<()> {
    let state_path = default_state_path(home);
    let mut state = State::load(&state_path)?;
    // the state says which calls were sent, across restarts; the recorder, kept for the whole
    // run, which messages were, so each upload carries only new ones
    let mut recorder = Recorder::default();

    let (mut seen, mut unlisted) = scan(home);
    report_unlisted(&unlisted);
    // a session still in its busy window when the watcher restarted stays busy for the rest of
    // it, so it gets its last poll. Writes from longer ago that the last upload missed only need
    // importing: once they land, the first heartbeat check polls for them
    let mut last_write = recent_write(&seen);
    let mut changed = !uploaded(&seen, &state);
    let mut last_import: Option<Instant> = None;
    let mut last_poll: Option<Instant> = None;
    let mut last_beat: Option<Instant> = None;
    let mut last_tier: Option<Instant> = None;
    let mut last_weekly_reset: Option<DateTime<Utc>> = None;
    let mut active_account: Option<String> = None;
    let mut had_login = None;
    log("watching agy's conversations");

    loop {
        let now = Instant::now();
        let (current, errors) = scan(home);
        if errors != unlisted {
            unlisted = errors;
            report_unlisted(&unlisted);
        }
        if current != seen {
            // a deleted database, or one that shows up again after its directory couldn't be
            // listed, is no sign agy is busy: only a write in the busy window is
            let fresh: BTreeMap<PathBuf, Fingerprint> = current
                .iter()
                .filter(|(path, fingerprint)| seen.get(*path) != Some(*fingerprint))
                .map(|(path, fingerprint)| (path.clone(), *fingerprint))
                .collect();
            if !fresh.is_empty() {
                changed = true;
                last_write = last_write.max(recent_write(&fresh));
            }
            seen = current;
        }
        let busy = last_write.is_some_and(|at| now.duration_since(at) < BUSY_FOR);

        let import_every = if busy { IMPORT_EVERY } else { IDLE_RETRY_EVERY };
        if changed && due(last_import, import_every, now) {
            last_import = Some(now);
            // the scan reports a directory that can't be listed
            let (dirs, _) = default_dirs(home);
            let (files, _) = listable_conversation_files(&dirs);
            let sink = Sink::Upload(clickhouse);
            let saved = Some(state_path.as_path());
            let stored = Stored::Ask;
            match import_changed(
                &files,
                dirs.len(),
                &sink,
                stored,
                &mut state,
                saved,
                &mut recorder,
            ) {
                Ok(report) => {
                    // a database that couldn't be read, such as one copied mid-checkpoint, gets
                    // another try each pass while agy is busy and every 15 minutes after
                    changed = report.failures > 0;
                    if report.requests > 0 || report.failures > 0 {
                        log(&format!(
                            "uploaded {} new or changed calls from {} changed conversations, {} unreadable",
                            report.requests, report.stats.conversations, report.failures
                        ));
                    }
                }
                Err(error) => {
                    // ClickHouse is down or refused the rows, whose messages the recorder already
                    // counts as written; starting it over makes the next pass send them again
                    recorder = Recorder::default();
                    log(&format!("import failed: {error:#}"));
                }
            }
        }

        let login = match collection {
            Collection::ImportOnly => None,
            Collection::Full => Login::find(home),
        };
        let current_account = login.as_ref().map(|login| login.account.clone());
        if current_account != active_account {
            active_account = current_account;
            last_tier = None;
            last_weekly_reset = None;
        }
        if had_login != Some(login.is_some()) {
            had_login = Some(login.is_some());
            match &login {
                Some(login) => log(&format!("reading Gemini limits for {}", login.account)),
                None if matches!(collection, Collection::ImportOnly) => {
                    log("importing conversations only, Gemini polling disabled")
                }
                None => log("no Antigravity login in T3 Code here, so only importing"),
            }
        }

        if let Some(login) = login {
            // check once on startup or after a login switch so an upgrade made while idle is caught
            if last_tier.is_none() {
                last_tier = Some(now);
                sync_tier(home, &login, clickhouse);
            }
            if busy && due(last_poll, POLL_EVERY, now) {
                last_poll = Some(now);
                match quota::poll(home, &login, clickhouse) {
                    Ok(usage) => {
                        last_beat = None;
                        let reset_jumped = observe_weekly_reset(&usage, &mut last_weekly_reset);
                        if reset_jumped || due(last_tier, TIER_EVERY, now) {
                            last_tier = Some(now);
                            sync_tier(home, &login, clickhouse);
                        }
                    }
                    Err(error) => log(&format!("quota poll failed: {error:#}")),
                }
            } else if !busy && due(last_beat, HEARTBEAT_EVERY, now) {
                last_beat = Some(now);
                match beat(home, &login, clickhouse) {
                    Ok(Some(usage)) => {
                        if observe_weekly_reset(&usage, &mut last_weekly_reset) {
                            last_tier = Some(now);
                            sync_tier(home, &login, clickhouse);
                        }
                    }
                    Ok(None) => {}
                    Err(error) => log(&format!("heartbeat failed: {error:#}")),
                }
            }
        }

        thread::sleep(SCAN_EVERY);
    }
}

fn due(last: Option<Instant>, every: Duration, now: Instant) -> bool {
    last.is_none_or(|at| now.duration_since(at) >= every)
}

/// Every conversation database with its size and modification times, and why any directory
/// couldn't be listed
fn scan(home: &Path) -> (BTreeMap<PathBuf, Fingerprint>, Vec<String>) {
    let (dirs, mut errors) = default_dirs(home);
    let (files, unlisted) = listable_conversation_files(&dirs);
    errors.extend(unlisted);
    let files = files
        .into_iter()
        .map(|path| {
            let fingerprint = Fingerprint::of(&path);
            (path, fingerprint)
        })
        .collect();
    (
        files,
        errors.iter().map(|error| format!("{error:#}")).collect(),
    )
}

/// Logs the directories that can't be listed, once each time that set changes
fn report_unlisted(errors: &[String]) {
    for error in errors {
        log(error);
    }
}

/// When the newest write came, as an instant, if it came within the busy window
fn recent_write(seen: &BTreeMap<PathBuf, Fingerprint>) -> Option<Instant> {
    let newest = seen.values().filter_map(Fingerprint::modified).max()?;
    let age = SystemTime::now().duration_since(newest).unwrap_or_default();
    (age < BUSY_FOR).then(|| Instant::now() - age)
}

/// Whether every database is as the last upload left it
fn uploaded(seen: &BTreeMap<PathBuf, Fingerprint>, state: &State) -> bool {
    seen.iter()
        .all(|(path, fingerprint)| state.unchanged(path, fingerprint))
}

/// Records a heartbeat when the last good poll still holds, and otherwise polls once, since calls
/// came after it: a session whose last poll failed, or one that ended while the watcher restarted
fn beat(home: &Path, login: &Login, clickhouse: &ClickHouse) -> Result<Option<quota::Usage>> {
    let holds = clickhouse.select(POLL_HOLDS, &[("account", &login.account)])?;
    match holds.trim() {
        "1" => {
            quota::heartbeat(login, clickhouse)?;
            Ok(None)
        }
        "0" => {
            log("calls came after the last good Gemini poll, so polling once");
            quota::poll(home, login, clickhouse).map(Some)
        }
        other => bail!("ClickHouse answered {other:?} to whether the last poll holds"),
    }
}

/// Tracks `gemini-weekly`'s reset time and returns true when it moves more than an hour later
fn observe_weekly_reset(usage: &quota::Usage, last_reset: &mut Option<DateTime<Utc>>) -> bool {
    let Some(reset) = usage
        .buckets()
        .find(|bucket| bucket.id == "gemini-weekly" && bucket.reset_time.timestamp() > 0)
        .map(|bucket| bucket.reset_time)
    else {
        return false;
    };
    let jumped = last_reset.is_some_and(|prev| (reset - prev).num_seconds() > RESET_JUMP_SECS);
    if last_reset.is_none_or(|prev| reset > prev) {
        *last_reset = Some(reset);
    }
    jumped
}

fn sync_tier(home: &Path, login: &Login, clickhouse: &ClickHouse) {
    match tier::sync(home, login, clickhouse) {
        Ok(tier::SyncOutcome::Recorded { tier, plan, since }) => {
            log(&format!(
                "Gemini plan changed to {} (${}/mo, tier {}) from {since} UTC",
                plan.name, plan.monthly_usd, tier.id
            ));
        }
        Ok(tier::SyncOutcome::Unchanged { .. }) => {}
        Err(error) => log(&format!("tier sync failed: {error:#}")),
    }
}

fn log(message: &str) {
    eprintln!(
        "{} usage daemon (agy): {message}",
        Local::now().format("%Y-%m-%d %I:%M:%S %p")
    );
}
