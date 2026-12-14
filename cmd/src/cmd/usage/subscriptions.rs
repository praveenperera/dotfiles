//! Save each transition and its delivery together before running any external command

use chrono::{DateTime, Utc};
use clap::Args;
use eyre::{bail, ensure, eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Stdio,
    str::FromStr,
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
    /// For example 'weekly.pace < -5' or 'five_hour.pace crosses_below 0'
    #[arg(long)]
    when: Option<Condition>,
    /// Wake the calling agent through homebased
    #[arg(
        long,
        requires = "when",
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
#[serde(rename_all = "snake_case")]
enum Window {
    Weekly,
    FiveHour,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Op {
    Below,
    Above,
    AtMost,
    AtLeast,
    CrossDown,
    CrossUp,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Condition {
    window: Window,
    op: Op,
    threshold: f64,
}
impl FromStr for Condition {
    type Err = eyre::Report;
    fn from_str(s: &str) -> Result<Self> {
        let words: Vec<_> = s.split_whitespace().collect();
        let [field, op, value] = words.as_slice() else {
            bail!("expected 'weekly.pace < -5' or 'five_hour.pace crosses_below 0'")
        };
        let window = match *field {
            "weekly.pace" => Window::Weekly,
            "five_hour.pace" => Window::FiveHour,
            _ => bail!("unknown pace field"),
        };
        let op = match *op {
            "<" => Op::Below,
            ">" => Op::Above,
            "<=" => Op::AtMost,
            ">=" => Op::AtLeast,
            "crosses_below" => Op::CrossDown,
            "crosses_above" => Op::CrossUp,
            _ => bail!("unknown comparison"),
        };
        let threshold = value.parse()?;
        ensure!(
            (-100.0..=100.0).contains(&threshold),
            "pace must be between -100 and 100"
        );
        Ok(Self {
            window,
            op,
            threshold,
        })
    }
}

impl Condition {
    fn value(&self, s: &Snapshot) -> Option<(f64, i64)> {
        let [a] = s.accounts.as_slice() else {
            return None;
        };
        let reading = match self.window {
            Window::Weekly => &a.weekly,
            Window::FiveHour => &a.five_hour,
        };
        match reading {
            Some(Reading::Live { pace, reset_at, .. }) => Some((*pace, *reset_at)),
            _ => None,
        }
    }
    fn matches(&self, v: f64) -> bool {
        match self.op {
            Op::Below => v < self.threshold,
            Op::Above => v > self.threshold,
            Op::AtMost | Op::CrossDown => v <= self.threshold,
            Op::AtLeast | Op::CrossUp => v >= self.threshold,
        }
    }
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
    condition: Option<Condition>,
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
        ensure!(
            args.when.is_none() || args.filter.account.is_some(),
            "a pace condition needs --account"
        );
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
            repeat: args.repeat || (!args.once && args.when.is_none()),
            condition: args.when,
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
    fn observe(&mut self, id: &str, all: &Snapshot) {
        if self.pending.is_some() {
            return;
        }
        let current = self.filter.select(all);
        let previous = self.previous.replace(current.clone());
        let ready = self
            .last_fired
            .is_none_or(|at| current.at - at >= i64::from(self.cooldown));
        if let Some(c) = &self.condition {
            let Some((value, reset)) = c.value(&current) else {
                return;
            };
            let prior = previous.as_ref().and_then(|s| Some((s.at, c.value(s)?)));
            if prior.is_some_and(|(_, (_, old))| old.abs_diff(reset) > 3600) {
                self.latched = false
            }
            if !c.matches(value) {
                self.latched = false;
                return;
            }
            if self.latched {
                return;
            }
            self.latched = true;
            if matches!(c.op, Op::CrossDown | Op::CrossUp)
                && !prior.is_some_and(|(at, (v, r))| {
                    (1..=150).contains(&(current.at - at))
                        && r.abs_diff(reset) <= 3600
                        && !c.matches(v)
                })
            {
                return;
            }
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

async fn deliver(action: &Action, event: &Event, condition: Option<&Condition>) -> Result<()> {
    let mut process = match action {
        Action::Script { path, cwd, origin } => {
            let mut p = Process::new(path);
            p.envs(origin).current_dir(cwd).stdin(Stdio::piped());
            p
        }
        Action::Notify { origin, message } => {
            let condition = condition.ok_or_else(|| eyre!("missing notification condition"))?;
            let (pace, _) = condition
                .value(&event.current)
                .ok_or_else(|| eyre!("missing trigger reading"))?;
            let account = &event.current.accounts[0].id;
            let window = match condition.window {
                Window::Weekly => "weekly",
                Window::FiveHour => "5-hour",
            };
            let text = format!(
                "{account} {window} pace is {pace:+.3} points. {}",
                message.as_deref().unwrap_or("")
            );
            let at = DateTime::<Utc>::from_timestamp(event.current.at + 1, 0)
                .ok_or_else(|| eyre!("invalid event time"))?
                .to_rfc3339();
            let mut p = Process::new("homebased");
            p.envs(origin).args([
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
                        sub.previous = Some(sub.filter.select(s));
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
                    serde_json::json!({"last_scan":r.last_scan,"running":r.last_scan.is_some_and(|at|now-at<=150),"errors":last.map(|s|&s.errors),"subscriptions":r.subscriptions.len()})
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
        let pending = Self::update(dir, |r| {
            r.latest = Some(snapshot.clone());
            let now = Utc::now().timestamp();
            r.last_scan = Some(now);
            r.subscriptions
                .retain(|_, s| s.expires.is_none_or(|t| t > now));
            for (id, sub) in &mut r.subscriptions {
                sub.observe(id, snapshot);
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
