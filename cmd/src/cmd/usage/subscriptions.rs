//! Save each transition and its delivery together before running any external command

use chrono::{DateTime, Utc};
use clap::Args;
use eyre::{ensure, eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tempfile::NamedTempFile;
use tokio::{io::AsyncWriteExt, process::Command as Process};
use uuid::Uuid;

use super::{Command, Filter, Reading, Snapshot};

#[derive(Debug, Clone, Args)]
pub struct Subscribe {
    #[command(flatten)]
    filter: Filter,
    /// jq filter returning one boolean, e.g. .current.weekly.pace < -5 with --account
    #[arg(long)]
    jq: Option<Predicate>,
    /// Wake the calling agent through homebased
    #[arg(
        long,
        requires = "jq",
        conflicts_with = "callback",
        required_unless_present = "callback"
    )]
    notify_self: bool,
    /// Custom instruction to include in the notification
    #[arg(long, requires = "notify_self")]
    message: Option<String>,
    /// Executable that reads a JSON event on stdin, every scan if no condition
    #[arg(long)]
    callback: Option<PathBuf>,
    /// Rearm after the condition clears
    #[arg(long, conflicts_with = "once")]
    repeat: bool,
    /// Stop after the first delivery (default for conditions)
    #[arg(long)]
    once: bool,
    /// Minimum seconds between deliveries
    #[arg(long, default_value_t = 0)]
    cooldown: u32,
    /// Expire after this many seconds
    #[arg(long,value_parser=clap::value_parser!(u32).range(1..))]
    ttl: Option<u32>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Predicate(String);

impl std::str::FromStr for Predicate {
    type Err = eyre::Report;

    fn from_str(source: &str) -> Result<Self> {
        ensure!(!source.trim().is_empty(), "empty jq predicate");
        // compile without running the filter against invented account data
        let predicate = Self(source.into());
        crate::runtime::block_on(predicate.execute(&[]))??;
        Ok(predicate)
    }
}

impl Predicate {
    async fn matches(&self, input: &serde_json::Value) -> Result<bool> {
        let output = self.execute(&serde_json::to_vec(input)?).await?;
        let [matched]: [bool; 1] =
            serde_json::from_slice(&output).wrap_err("jq must return exactly one boolean")?;
        Ok(matched)
    }

    async fn execute(&self, input: &[u8]) -> Result<Vec<u8>> {
        // stop at the second result, even for a generator with unbounded output
        let program = format!(
            "[limit(2; ({}\n)) | if type == \"boolean\" then . else error(\"expected a boolean\") end]",
            self.0
        );
        tokio::time::timeout(Duration::from_secs(2), async {
            let mut child = Process::new("jq")
                .args(["-Mc", &program])
                .kill_on_drop(true)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .wrap_err("cannot start jq")?;
            let mut stdin = child.stdin.take().unwrap();
            let (write, output) = tokio::join!(
                async move { stdin.write_all(input).await },
                child.wait_with_output()
            );
            let output = output?;
            ensure!(
                output.status.success(),
                "jq failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
            write?;
            Ok(output.stdout)
        })
        .await
        .wrap_err("jq timeout")?
    }
}
fn live_reset(reading: &Option<Reading>) -> Option<i64> {
    match reading {
        Some(Reading::Live { reset_at, .. }) => Some(*reset_at),
        _ => None,
    }
}

fn same_window(old: &Option<Reading>, new: &Option<Reading>) -> bool {
    live_reset(old)
        .zip(live_reset(new))
        .is_some_and(|(a, b)| a.abs_diff(b) <= 3600)
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Script {
        origin: BTreeMap<String, String>,
        path: PathBuf,
        cwd: PathBuf,
    },
    Notify {
        origin: BTreeMap<String, String>,
        message: Option<String>,
    },
}
#[derive(Clone, Serialize, Deserialize)]
struct Event {
    id: String,
    subscription: String,
    previous: Option<Snapshot>,
    current: Snapshot,
}
#[derive(Clone, Serialize, Deserialize)]
struct Subscription {
    filter: Filter,
    condition: Option<Predicate>,
    action: Action,
    repeat: bool,
    expires: Option<i64>,
    cooldown: u32,
    last_fired: Option<i64>,
    previous: Option<Snapshot>,
    latched: bool,
    pending: Option<Event>,
    error: Option<String>,
}

impl Subscription {
    fn new(args: Subscribe, now: i64) -> Result<Self> {
        let origin: BTreeMap<_, _> = SESSION
            .into_iter()
            .filter_map(|k| {
                env::var(k)
                    .ok()
                    .filter(|v| !v.is_empty())
                    .map(|v| (k.to_string(), v))
            })
            .collect();
        let action = if let Some(path) = args.callback {
            use std::os::unix::fs::PermissionsExt;
            let path = path.canonicalize()?;
            ensure!(
                path.is_file() && path.metadata()?.permissions().mode() & 0o111 != 0,
                "callback must be executable"
            );
            Action::Script {
                origin,
                path,
                cwd: env::current_dir()?,
            }
        } else {
            ensure!(!origin.is_empty(), "--notify-self needs an agent session");
            Action::Notify {
                origin,
                message: args.message,
            }
        };
        Ok(Self {
            filter: args.filter,
            repeat: args.repeat || (!args.once && args.jq.is_none()),
            condition: args.jq,
            action,
            expires: args.ttl.map(|t| now + i64::from(t)),
            cooldown: args.cooldown,
            last_fired: None,
            previous: None,
            latched: false,
            pending: None,
            error: None,
        })
    }
    async fn observe(&mut self, id: &str, all: &Snapshot) {
        if self.pending.is_some() {
            return;
        }
        let current = self.filter.select(all);
        // a failed fetch is not a sample. Keep the last known reading for one missed scan
        if self.condition.is_some() && current.accounts.is_empty() && !current.errors.is_empty() {
            return;
        }
        let previous = self.previous.replace(current.clone());
        let ready = self
            .last_fired
            .is_none_or(|at| current.at - at >= i64::from(self.cooldown));
        if let Some(predicate) = &self.condition {
            let prior = previous
                .as_ref()
                .filter(|s| (1..=150).contains(&(current.at - s.at)));

            let input = if self.filter.account.is_some() {
                let [account] = current.accounts.as_slice() else {
                    return;
                };
                if live_reset(&account.weekly).is_none() {
                    return;
                }
                if previous
                    .as_ref()
                    .and_then(|s| s.accounts.first())
                    .is_some_and(|a| {
                        live_reset(&a.weekly).is_some() && !same_window(&a.weekly, &account.weekly)
                    })
                {
                    self.latched = false;
                }
                let mut old = prior.and_then(|s| s.accounts.first()).cloned();
                if let Some(a) = &mut old {
                    if !same_window(&a.weekly, &account.weekly) {
                        a.weekly = None;
                    }
                    if !same_window(&a.five_hour, &account.five_hour) {
                        a.five_hour = None;
                    }
                }
                serde_json::json!({"current":account, "previous":old})
            } else {
                serde_json::json!({"current":current, "previous":prior})
            };
            let matched = match predicate.matches(&input).await {
                Ok(value) => {
                    self.error = None;
                    value
                }
                Err(error) => {
                    self.error = Some(format!("{error:#}"));
                    return;
                }
            };
            if !matched {
                self.latched = false;
                return;
            }
            if self.latched || !ready {
                return;
            }
            self.latched = true;
        }
        if !ready {
            return;
        }
        self.last_fired = Some(current.at);
        self.pending = Some(Event {
            id: Uuid::new_v4().to_string(),
            subscription: id.into(),
            previous,
            current,
        });
    }
}

const SESSION: [&str; 5] = [
    "T3CODE_THREAD_ID",
    "CODEX_THREAD_ID",
    "CODEX_SESSION_ID",
    "CLAUDE_CODE_SESSION_ID",
    "ANTIGRAVITY_CONVERSATION_ID",
];

async fn deliver(action: &Action, event: &Event, condition: Option<&Predicate>) -> Result<()> {
    let mut process = match action {
        Action::Script { path, cwd, .. } => {
            let mut p = Process::new(path);
            p.current_dir(cwd).stdin(Stdio::piped());
            p
        }
        Action::Notify { message, .. } => {
            let condition = condition.ok_or_else(|| eyre!("missing notification condition"))?;
            let subject = match event.current.accounts.as_slice() {
                [account] => match &account.weekly {
                    Some(Reading::Live { pace, .. }) => {
                        format!("{} weekly pace {pace:+.3} points", account.id)
                    }
                    _ => account.id.clone(),
                },
                accounts => format!("{} accounts", accounts.len()),
            };
            let text = format!(
                "Usage alert ({subject}): {}. {}",
                condition.0,
                message.as_deref().unwrap_or("")
            );
            let at = DateTime::<Utc>::from_timestamp(event.current.at + 1, 0)
                .ok_or_else(|| eyre!("invalid event time"))?
                .to_rfc3339();
            let mut p = Process::new("homebased");
            p.args([
                "message",
                "send",
                "--self",
                "--at",
                &at,
                "--message-id",
                &event.id,
                "--message",
                text.trim(),
            ]);
            p
        }
    };
    process.env_remove("HOMEBASED_TASK_ID");
    for key in SESSION {
        process.env_remove(key);
    }
    let (Action::Script { origin, .. } | Action::Notify { origin, .. }) = action;
    process.envs(origin);
    let mut child = process.kill_on_drop(true).stdout(Stdio::null()).spawn()?;
    if let Some(mut input) = child.stdin.take() {
        input.write_all(&serde_json::to_vec(event)?).await?;
    }
    let status = child.wait().await?;
    ensure!(status.success(), "delivery exited with {status}");
    Ok(())
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Registry {
    latest: Option<Snapshot>,
    last_scan: Option<i64>,
    subscriptions: BTreeMap<String, Subscription>,
}

impl Registry {
    fn update<T>(dir: &Path, edit: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let lock = fs::File::create(dir.join("registry.lock"))?;
        lock.lock()?;
        let path = dir.join("subscriptions.json");
        let mut state: Self = match fs::read(&path) {
            // decode numeric tokens before serde buffers internally tagged readings
            Ok(raw) => serde_json::from_value(serde_json::from_slice(&raw)?)?,
            Err(e) if e.kind() == ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e.into()),
        };
        let result = edit(&mut state)?;
        let tmp = NamedTempFile::new_in(dir)?;
        serde_json::to_writer(&tmp, &state)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path)?;
        Ok(result)
    }

    pub(super) fn command(dir: &Path, command: Command, json: bool) -> Result<()> {
        let now = Utc::now().timestamp();
        let result = Self::update(dir, |r| {
            Ok(match command {
                Command::Subscribe(args) => {
                    let mut sub = Subscription::new(args, now)?;
                    let id = Uuid::new_v4().to_string();
                    if let Some(s) = r.latest.as_ref().filter(|s| now - s.at <= 90) {
                        let selected = sub.filter.select(s);
                        if sub.filter.account.is_some() || sub.filter.provider.is_some() {
                            ensure!(
                                !selected.accounts.is_empty()
                                    || s.errors.keys().any(|k| k != "speed"),
                                "unknown account or provider, see cmd usage accounts"
                            );
                        }
                        sub.previous = Some(selected);
                    }
                    r.subscriptions.insert(id.clone(), sub);
                    serde_json::json!({"id":id})
                }
                Command::Unsubscribe { id } => {
                    ensure!(
                        r.subscriptions.remove(&id).is_some(),
                        "no such subscription"
                    );
                    serde_json::json!({"removed":id})
                }
                Command::Subscriptions => serde_json::to_value(&r.subscriptions)?,
                Command::Status => {
                    let last = r.latest.as_ref();
                    let failures: BTreeMap<_, _> = r
                        .subscriptions
                        .iter()
                        .filter_map(|(id, s)| Some((id, s.error.as_ref()?)))
                        .collect();
                    serde_json::json!({"last_scan":r.last_scan,"running":r.last_scan.is_some_and(|at|now-at<=150),"errors":last.map(|s|&s.errors),"subscriptions":r.subscriptions.len(),"delivery_errors":failures})
                }
                _ => unreachable!(),
            })
        })?;
        if json {
            println!("{result}")
        } else {
            println!("{}", serde_json::to_string_pretty(&result)?)
        }
        Ok(())
    }
    pub(super) fn tick(dir: &Path, snapshot: &Snapshot) -> Result<()> {
        let subscriptions = Self::update(dir, |r| {
            r.latest = Some(snapshot.clone());
            let now = Utc::now().timestamp();
            r.last_scan = Some(now);
            r.subscriptions
                .retain(|_, s| s.expires.is_none_or(|t| t > now));
            Ok(r.subscriptions.clone())
        })?;
        if subscriptions.is_empty() {
            return Ok(());
        }
        // run jq outside the registry lock so agents can still register or cancel
        let observed = crate::runtime::block_on(futures::future::join_all(
            subscriptions.into_iter().map(|(id, mut sub)| async move {
                sub.observe(&id, snapshot).await;
                (id, sub)
            }),
        ))?;
        let pending = Self::update(dir, |r| {
            for (id, sub) in observed {
                if let Some(saved) = r.subscriptions.get_mut(&id) {
                    *saved = sub;
                }
            }
            Ok(r.subscriptions.clone())
        })?;
        crate::runtime::block_on(async {
            futures::future::try_join_all(
                pending
                    .into_iter()
                    .filter(|(_, s)| s.pending.is_some())
                    .map(|(id, sub)| async move {
                        let event = sub.pending.as_ref().unwrap();
                        let result = tokio::time::timeout(
                            Duration::from_secs(45),
                            deliver(&sub.action, event, sub.condition.as_ref()),
                        )
                        .await
                        .wrap_err("delivery timeout")
                        .and_then(|r| r);
                        Self::update(dir, |r| {
                            if let Some(saved) = r.subscriptions.get_mut(&id) {
                                match result {
                                    Err(e) => {
                                        eprintln!("subscription {id}: {e:#}");
                                        saved.error = Some(format!("{e:#}"));
                                    }
                                    Ok(()) if saved.repeat => {
                                        saved.pending = None;
                                        saved.error = None;
                                    }
                                    Ok(()) => {
                                        r.subscriptions.remove(&id);
                                    }
                                }
                            }
                            Ok(())
                        })
                    }),
            )
            .await
        })??;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(at: i64, pace: f64) -> Snapshot {
        serde_json::from_value(serde_json::json!({
            "at":at,"providers":{},"errors":{},
            "accounts":[{"id":"codex-abcd","provider":"codex","weight":1.,
            "weekly":{"status":"live","observed_at":at,"reset_at":604800,"used":25.,"pace":pace}}]
        }))
        .unwrap()
    }
    fn watch(filter: &str) -> Subscription {
        Subscription::new(
            Subscribe {
                filter: Filter {
                    account: Some("codex-abcd".into()),
                    provider: None,
                },
                jq: Some(Predicate(filter.into())),
                notify_self: false,
                message: None,
                callback: Some("/bin/sh".into()),
                repeat: true,
                once: false,
                cooldown: 180,
                ttl: None,
            },
            0,
        )
        .unwrap()
    }
    #[tokio::test]
    async fn short_outage_needs_two_live_readings_for_a_crossing() {
        let mut sub = watch(".previous.weekly.pace > 0 and .current.weekly.pace <= 0");
        sub.observe("alert", &sample(60, 0.01)).await;
        sub.observe(
            "alert",
            &Snapshot {
                at: 120,
                errors: [("lookout".into(), "offline".into())].into(),
                ..Default::default()
            },
        )
        .await;
        assert!(sub.pending.is_none());
        sub.observe("alert", &sample(180, 0.)).await;
        let event = sub.pending.unwrap();
        assert_eq!(event.previous.unwrap().at, 60);
        assert_eq!(event.current.at, 180);
    }
    #[tokio::test]
    async fn persistent_level_fires_when_cooldown_ends() {
        let mut sub = watch(".current.weekly.pace < -5");
        sub.observe("alert", &sample(60, -6.)).await;
        assert_eq!(sub.pending.take().unwrap().current.at, 60);
        sub.observe("alert", &sample(120, -4.)).await;
        sub.observe("alert", &sample(180, -7.)).await;
        assert!(sub.pending.is_none());
        sub.observe("alert", &sample(240, -7.)).await;
        assert_eq!(sub.pending.unwrap().current.at, 240);
    }
}
