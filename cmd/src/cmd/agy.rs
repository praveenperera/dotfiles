//! Antigravity (agy) operations
//!
//! `cmd agy import` loads agy's conversations into the chat history ClickHouse that
//! homelab's ai5090/chat-history/schema.sql defines. agy talks to Google directly, so the CLI
//! proxy that records Claude and Codex calls never sees these; agy keeps each conversation in a
//! SQLite database of protobuf blobs instead, which this reads. See [`calls`] for how a
//! conversation becomes model calls, and [`proto`] for where the field numbers come from.
//! `cmd agy quota` reads the account's Gemini limits into chat.quota, and `cmd agy watch` does
//! both on its own while agy is busy, and nothing that reaches Google while it is idle

mod calls;
mod clickhouse;
mod conversation;
mod proto;
mod quota;
mod rows;
mod state;
#[cfg(test)]
mod tests;
mod watch;

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use eyre::{bail, Result, WrapErr};

use calls::Stats;
use clickhouse::ClickHouse;
use conversation::{login_account, Conversation};
use rows::{Recorder, Session, Tables};
use state::{Fingerprint, State};

/// Buffered rows past this size are uploaded before the next conversation is read
const FLUSH_BYTES: usize = 64 << 20;

#[derive(Debug, Clone, Subcommand)]
pub enum AgyCmd {
    /// Import agy's conversations into the chat history ClickHouse
    ///
    /// Reads every conversation database of the agy CLI (~/.gemini/antigravity-cli) and of T3
    /// Code's Antigravity provider (~/.t3/userdata/providers/antigravity) on this machine, and
    /// uploads the conversations that changed since the last upload as chat.requests rows with
    /// source antigravity, with their messages in chat.nodes and chat.blobs
    #[command(visible_alias = "i")]
    Import(ImportArgs),

    /// Read the Gemini limits of T3's Antigravity login once into chat.quota
    ///
    /// Runs the agy CLI's `/usage` as T3's login, and stores its structured reply whole with
    /// provider gemini, as the CLI proxy stores Claude's and Codex's
    #[command(visible_alias = "q")]
    Quota(QuotaArgs),

    /// Import conversations and read the Gemini limits while agy is busy
    ///
    /// Checks every 15 seconds whether agy wrote to a conversation database. From the first write
    /// until 10 minutes after the last one, it uploads changed conversations and reads the limits
    /// every 2 minutes; while agy is idle it calls nothing at Google, and every 15 minutes records
    /// that the last reading still holds. Without T3's Antigravity login, as on a machine that
    /// only runs the agy CLI, it only imports. It runs until stopped; homebased keeps it running
    /// as a standing service
    #[command(visible_alias = "w")]
    Watch(WatchArgs),
}

/// Where the chat history ClickHouse is and how to sign in to it
#[derive(Debug, Clone, Args)]
pub struct ConnectionArgs {
    #[arg(long, default_value = "http://code.camel-scylla.ts.net:8123")]
    endpoint: String,

    #[arg(long, default_value = "chat")]
    user: String,

    /// Defaults to ~/.config/chat-history/password
    #[arg(long)]
    password_file: Option<PathBuf>,
}

impl ConnectionArgs {
    fn connect(&self, home: &Path) -> Result<ClickHouse> {
        let password_file = self
            .password_file
            .clone()
            .unwrap_or_else(|| home.join(".config/chat-history/password"));
        let password = fs::read_to_string(&password_file).wrap_err_with(|| {
            format!(
                "reading the ClickHouse password from {}",
                password_file.display()
            )
        })?;

        ClickHouse::new(&self.endpoint, &self.user, password.trim())
    }
}

#[derive(Debug, Clone, Args)]
pub struct ImportArgs {
    /// A directory of conversation databases; repeatable. Defaults to the agy CLI's and T3's
    /// Antigravity directories on this machine
    #[arg(long = "dir")]
    dirs: Vec<PathBuf>,

    #[command(flatten)]
    connection: ConnectionArgs,

    /// Read everything and print the summary without uploading
    #[arg(long)]
    dry_run: bool,

    /// Write the rows to <table>.ndjson files in this directory instead of uploading them,
    /// replacing those of an earlier dump
    #[arg(long, conflicts_with = "dry_run")]
    dump: Option<PathBuf>,

    /// Read every database, not only those changed since the last upload
    #[arg(long)]
    all: bool,

    /// Where uploaded databases are recorded. Defaults to
    /// $XDG_STATE_HOME/agy-import/uploaded.json
    #[arg(long)]
    state_file: Option<PathBuf>,
}

#[derive(Debug, Clone, Args)]
pub struct QuotaArgs {
    #[command(flatten)]
    connection: ConnectionArgs,
}

#[derive(Debug, Clone, Args)]
pub struct WatchArgs {
    #[command(flatten)]
    connection: ConnectionArgs,
}

pub fn run(subcommand: AgyCmd) -> Result<()> {
    let home = crate::fsutil::home_dir()?;
    match subcommand {
        AgyCmd::Import(args) => import(&args, &home),
        AgyCmd::Quota(args) => {
            let clickhouse = args.connection.connect(&home)?;
            let (login, usage) = quota::poll_once(&home, &clickhouse)?;
            println!("{}", login.account);
            for bucket in usage.buckets() {
                let left = 100.0 * bucket.remaining_fraction;
                println!(
                    "  {}: {left:.1}% left, resets {}",
                    bucket.id, bucket.reset_time
                );
            }
            Ok(())
        }
        AgyCmd::Watch(args) => watch::run(&home, &args.connection.connect(&home)?),
    }
}

enum Sink<'a> {
    Upload(&'a ClickHouse),
    Dump(PathBuf),
    Discard,
}

impl Sink<'_> {
    fn write(&self, tables: &Tables) -> Result<()> {
        for (table, rows) in tables.in_order() {
            match self {
                Self::Upload(clickhouse) => clickhouse.insert(table, rows)?,
                Self::Dump(dir) => {
                    let path = dir.join(format!("{table}.ndjson"));
                    let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
                    file.write_all(rows)?;
                }
                Self::Discard => {}
            }
        }

        Ok(())
    }

    fn done(&self) -> &'static str {
        match self {
            Self::Upload(_) => "uploaded",
            Self::Dump(_) => "written",
            Self::Discard => "found",
        }
    }
}

/// What one pass over the conversation databases read and wrote
#[derive(Default)]
struct Report {
    databases: usize,
    dirs: usize,
    unchanged: usize,
    failures: usize,
    stats: Stats,
    requests: usize,
    nodes: usize,
    blobs: usize,
}

impl Report {
    fn print(&self, done: &str) {
        println!(
            "{} databases in {} directories, {} unchanged since the last upload",
            self.databases, self.dirs, self.unchanged
        );
        println!("{}", self.stats);
        println!(
            "{} requests, {} nodes, {} blobs {done}",
            self.requests, self.nodes, self.blobs
        );
    }
}

fn import(args: &ImportArgs, home: &Path) -> Result<()> {
    let dirs = if args.dirs.is_empty() {
        let (dirs, errors) = default_dirs(home);
        if let Some(error) = errors.into_iter().next() {
            return Err(error);
        }
        dirs
    } else {
        args.dirs.clone()
    };
    let state_path = args
        .state_file
        .clone()
        .unwrap_or_else(|| default_state_path(home));

    // a missing directory fails here, before a dump empties the files of an earlier one
    let files = conversation_files(&dirs)?;
    let clickhouse;
    let sink = if args.dry_run {
        Sink::Discard
    } else if let Some(dir) = &args.dump {
        start_dump(dir)?;
        Sink::Dump(dir.clone())
    } else {
        clickhouse = args.connection.connect(home)?;
        Sink::Upload(&clickhouse)
    };

    // only an upload is remembered; a dry run or dump reads everything each time
    let remember = matches!(sink, Sink::Upload(_));
    let mut state = if remember && !args.all {
        State::load(&state_path)?
    } else {
        State::default()
    };

    let saved = remember.then_some(state_path.as_path());
    let mut recorder = Recorder::default();
    let report = import_changed(&files, dirs.len(), &sink, &mut state, saved, &mut recorder)?;
    report.print(sink.done());

    if report.failures > 0 {
        bail!("{} databases could not be read", report.failures);
    }

    Ok(())
}

/// Reads the databases in `files`, listed from `dirs` directories, that changed since `state` last
/// saw them, writes their rows to `sink`, and records them in `state`, saving it to `state_path`
/// after each upload. A database that can't be read is skipped and counted, so the rest still
/// land. `recorder` skips rows it already wrote, so one kept between calls uploads only what
/// changed
fn import_changed(
    files: &[PathBuf],
    dirs: usize,
    sink: &Sink,
    state: &mut State,
    state_path: Option<&Path>,
    recorder: &mut Recorder,
) -> Result<Report> {
    let mut report = Report {
        databases: files.len(),
        dirs,
        ..Report::default()
    };

    let (requests, nodes, blobs) = (
        recorder.request_count,
        recorder.node_count,
        recorder.blob_count,
    );
    let mut pending = Vec::new();
    let mut accounts: HashMap<PathBuf, Option<String>> = HashMap::new();
    for path in files {
        let fingerprint = Fingerprint::of(path);
        if state.unchanged(path, &fingerprint) {
            report.unchanged += 1;
            continue;
        }

        let conversation = match Conversation::load(path) {
            Ok(conversation) => conversation,
            Err(error) => {
                eprintln!("skipping {}: {error:#}", path.display());
                report.failures += 1;
                continue;
            }
        };

        let dir = path.parent().unwrap_or(path);
        let account = accounts
            .entry(dir.to_owned())
            .or_insert_with(|| login_account(dir))
            .clone();
        let session = Session::new(&conversation, account);
        for call in calls::calls(&conversation, &mut report.stats) {
            recorder.add(&session, &call);
        }

        pending.push((path.clone(), fingerprint));
        if recorder.tables.byte_len() >= FLUSH_BYTES {
            flush(sink, recorder, &mut pending, state, state_path)?;
        }
    }

    flush(sink, recorder, &mut pending, state, state_path)?;
    report.requests = recorder.request_count - requests;
    report.nodes = recorder.node_count - nodes;
    report.blobs = recorder.blob_count - blobs;
    Ok(report)
}

/// Uploads the buffered rows, then records the databases they came from
fn flush(
    sink: &Sink,
    recorder: &mut Recorder,
    pending: &mut Vec<(PathBuf, Fingerprint)>,
    state: &mut State,
    state_path: Option<&Path>,
) -> Result<()> {
    sink.write(&recorder.take())?;
    for (path, fingerprint) in pending.drain(..) {
        state.mark(path, fingerprint);
    }

    match state_path {
        Some(path) => state.save(path),
        None => Ok(()),
    }
}

/// Each table's file gets appended to as rows are flushed, so a dump starts from empty ones
fn start_dump(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    for (table, _) in Tables::default().in_order() {
        let path = dir.join(format!("{table}.ndjson"));
        fs::write(&path, b"").wrap_err_with(|| format!("emptying {}", path.display()))?;
    }

    Ok(())
}

/// The agy CLI keeps conversations under ~/.gemini; T3 runs Antigravity with a directory of its
/// own per provider instance and app, such as antigravity-acp
/// agy's conversation directories that exist, and the errors of the T3 provider directories that
/// couldn't be listed, which may hide some
fn default_dirs(home: &Path) -> (Vec<PathBuf>, Vec<eyre::Report>) {
    let mut dirs = vec![home.join(".gemini/antigravity-cli/conversations")];
    let mut errors = Vec::new();
    let providers = home.join(".t3/userdata/providers/antigravity");
    let instances = subdirs(&providers).unwrap_or_else(|error| {
        errors.push(error);
        Vec::new()
    });
    for instance in instances {
        match subdirs(&instance) {
            Ok(apps) => dirs.extend(apps.into_iter().map(|app| app.join("conversations"))),
            Err(error) => errors.push(error),
        }
    }

    dirs.retain(|dir| dir.is_dir());
    (dirs, errors)
}

/// The directories in `dir`; none when it doesn't exist, as when T3 has no Antigravity provider
fn subdirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error).wrap_err_with(|| format!("listing {}", dir.display())),
    };

    let mut dirs = Vec::new();
    for entry in entries {
        let path = entry
            .wrap_err_with(|| format!("listing {}", dir.display()))?
            .path();
        // an entry removed since the listing is skipped, one that can't be read is an error
        match fs::metadata(&path) {
            Ok(metadata) if metadata.is_dir() => dirs.push(path),
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).wrap_err_with(|| format!("reading {}", path.display()));
            }
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn conversation_files(dirs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for dir in dirs {
        files.extend(dir_files(dir)?);
    }

    files.sort();
    Ok(files)
}

/// The conversation databases of every directory that can be listed, and the errors of those
/// that can't, so one directory T3 is removing doesn't hide the others
fn listable_conversation_files(dirs: &[PathBuf]) -> (Vec<PathBuf>, Vec<eyre::Report>) {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    for dir in dirs {
        match dir_files(dir) {
            Ok(found) => files.extend(found),
            Err(error) => errors.push(error),
        }
    }

    files.sort();
    (files, errors)
}

fn dir_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let entries = fs::read_dir(dir).wrap_err_with(|| format!("listing {}", dir.display()))?;
    for entry in entries {
        let path = entry
            .wrap_err_with(|| format!("listing {}", dir.display()))?
            .path();
        if path.extension().is_some_and(|ext| ext == "db") {
            files.push(path);
        }
    }

    Ok(files)
}

fn default_state_path(home: &Path) -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/state"));
    base.join("agy-import/uploaded.json")
}
