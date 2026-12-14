//! Machine-local subscriptions to account readings shared by Lookout

mod publish;
mod readings;
mod subscriptions;
use super::{agy::watch::Collection, chat_history::ConnectionArgs};
use clap::{Args, Subcommand};
use eyre::{ensure, Result, WrapErr};
use readings::{Reading, Snapshot};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use subscriptions::{Registry, Subscribe};

#[derive(Debug, Clone, Subcommand)]
pub enum Command {
    /// Read account limits and unrounded pace from Lookout
    Accounts(Filter),
    /// Run the local subscription service and optionally collect Antigravity data
    Daemon {
        /// Publish dashboard files here instead of running local subscriptions
        #[arg(long, requires = "queries", conflicts_with = "agy")]
        publish: Option<PathBuf>,
        /// Lookout SQL directory
        #[arg(long, requires = "publish")]
        queries: Option<PathBuf>,
        /// Process one scan and exit
        #[arg(long, conflicts_with = "agy")]
        once: bool,
        /// Collect local conversations. Use --agy=import-only on secondary machines
        #[arg(long,value_enum,num_args=0..=1,default_missing_value="full",require_equals=true)]
        agy: Option<Collection>,
        #[command(flatten)]
        connection: ConnectionArgs,
    },
    /// Register a persistent alert or script and return immediately
    Subscribe(Subscribe),
    /// Show saved subscriptions and pending deliveries
    Subscriptions,
    /// Remove a subscription and cancel any outstanding retries
    Unsubscribe { id: String },
    /// Show the last daemon scan and source errors
    Status,
}

#[derive(Clone, Debug, Default, Args, serde::Serialize, serde::Deserialize)]
pub struct Filter {
    /// Stable account key from accounts
    #[arg(long, conflicts_with = "provider")]
    account: Option<String>,
    /// Limit the result to one provider
    #[arg(long)]
    provider: Option<String>,
}

impl Filter {
    fn select(&self, snapshot: &Snapshot) -> Snapshot {
        let mut result = snapshot.clone();
        result.accounts.retain(|a| {
            self.account.as_ref().is_none_or(|id| id == &a.id)
                && self.provider.as_ref().is_none_or(|p| p == &a.provider)
        });
        if self.provider.is_some() {
            result.summarize();
        } else if self.account.is_some() {
            result.providers.clear();
        }
        result
    }
}

fn show(reading: &Option<Reading>) -> String {
    match reading {
        Some(Reading::Live { used, pace, .. }) => format!("{used:.1}% {pace:+.2}"),
        Some(Reading::NoReset { used, .. }) => format!("{used:.1}% no reset"),
        Some(Reading::Reset { .. }) => "reset".into(),
        Some(Reading::Stale { .. }) => "stale".into(),
        None => "-".into(),
    }
}

fn scan() -> Result<Snapshot> {
    let base = std::env::var("CMD_USAGE_URL")
        .unwrap_or_else(|_| "https://lookout.camel-scylla.ts.net".into());
    crate::runtime::block_on(readings::fetch(base.trim_end_matches('/')))?
}

fn daemon(
    dir: &Path,
    agy: Option<Collection>,
    connection: ConnectionArgs,
    once: bool,
) -> Result<()> {
    let owner = fs::File::create(dir.join("daemon.lock"))?;
    owner.try_lock().wrap_err("usage daemon already running")?;
    let collector = if let Some(collection) = agy {
        let home = crate::fsutil::home_dir()?;
        Some(std::thread::spawn(move || loop {
            if let Err(e) = connection
                .connect(&home)
                .and_then(|db| super::agy::watch::run(&home, &db, collection))
            {
                eprintln!("Antigravity collector: {e:#}");
            }
            std::thread::sleep(Duration::from_secs(60));
        }))
    } else {
        None
    };
    loop {
        let start = std::time::Instant::now();
        ensure!(
            !collector
                .as_ref()
                .is_some_and(|handle| handle.is_finished()),
            "Antigravity collector stopped"
        );
        let snapshot = scan().unwrap_or_else(|e| Snapshot {
            at: chrono::Utc::now().timestamp(),
            errors: [("lookout".into(), format!("{e:#}"))].into(),
            ..Default::default()
        });
        if once {
            return Registry::tick(dir, &snapshot);
        }
        match Registry::tick(dir, &snapshot) {
            Ok(()) => (),
            Err(e) => eprintln!("usage scan failed: {e:#}"),
        }
        std::thread::sleep(Duration::from_secs(60).saturating_sub(start.elapsed()));
    }
}

/// Runs an account query or manages the local daemon
pub fn run(command: Command, json: bool) -> Result<()> {
    if let Command::Accounts(filter) = command {
        let s = filter.select(&scan()?);
        if json {
            println!("{}", serde_json::to_string(&s)?);
        } else {
            for (name, error) in &s.errors {
                eprintln!("{name}: {error}");
            }
            println!(
                "{:<22} {:<22} 5-hour used / pace",
                "Account", "Weekly used / pace"
            );
            if filter.account.is_none() {
                for (name, p) in &s.providers {
                    if p.accounts > 1 {
                        if let Some(total) = &p.weekly {
                            println!(
                                "{:<22} {:.1}% {:+.2}",
                                format!("{name} combined"),
                                total.used,
                                total.pace
                            );
                        }
                    }
                }
            }
            for a in &s.accounts {
                println!(
                    "{:<22} {:<22} {}",
                    a.id,
                    show(&a.weekly),
                    show(&a.five_hour)
                );
            }
        }
        ensure!(!s.accounts.is_empty(), "no matching accounts");
        return Ok(());
    }
    if let Command::Daemon {
        publish: Some(dir),
        queries: Some(queries),
        once,
        ..
    } = &command
    {
        return crate::runtime::block_on(publish::run(dir, queries, *once))?;
    }
    let dir = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or(crate::fsutil::home_dir()?.join(".local/state"))
        .join("cmd/usage");
    fs::create_dir_all(&dir)?;
    match command {
        Command::Daemon {
            agy,
            connection,
            once,
            ..
        } => daemon(&dir, agy, connection, once),
        Command::Accounts(_) => unreachable!(),
        other => Registry::command(&dir, other, json),
    }
}
