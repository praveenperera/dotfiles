//! Cursor SDK checkpoints contain ordered messages. Only the run has token totals
mod billing;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
    thread,
    time::Duration,
};

use chrono::{DateTime, Utc};
use clap::{Args, Subcommand};
use eyre::{bail, ensure, ContextCompat, Result, WrapErr};
use prost::Message;
use rusqlite::{types::ValueRef, Connection, OpenFlags, Row};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::chat_history::{
    clickhouse::ClickHouse,
    rows::{canonical, push_message, Call, Content, Recorder, Request, Session, Source},
    ConnectionArgs,
};

#[derive(Debug, Clone, Subcommand)]
pub enum CursorCmd {
    /// Match Cursor Agent API charges to imported runs, optionally once an hour
    Billing(billing::Args),
    /// Upload terminal Cursor SDK runs and their message histories
    Import {
        #[command(flatten)]
        args: Options,
        /// Read every run without connecting to ClickHouse
        #[arg(long)]
        dry_run: bool,
        /// Rebuild runs already in ClickHouse
        #[arg(long)]
        all: bool,
    },
    /// Import new runs every two minutes
    Watch(Options),
}

#[derive(Debug, Clone, Args)]
pub struct Options {
    /// Cursor projects directory, defaults to ~/.cursor/projects
    #[arg(long)]
    projects: Option<PathBuf>,
    #[command(flatten)]
    connection: ConnectionArgs,
}

pub fn run(command: CursorCmd) -> Result<()> {
    let home = crate::fsutil::home_dir()?;
    let (args, dry_run, all, watch) = match command {
        CursorCmd::Billing(args) => return billing::run(args, &home),
        CursorCmd::Import { args, dry_run, all } => (args, dry_run, all, false),
        CursorCmd::Watch(args) => (args, false, false, true),
    };
    let projects = args
        .projects
        .unwrap_or_else(|| home.join(".cursor/projects"));
    let db = (!dry_run)
        .then(|| args.connection.connect(&home))
        .transpose()?;
    loop {
        let result = import(&projects, db.as_ref(), all);
        if !watch {
            return result;
        }
        if let Err(error) = result {
            eprintln!("Cursor import: {error:#}");
        }
        thread::sleep(Duration::from_secs(120));
    }
}

fn directories(path: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    Ok(dirs)
}

enum Stored {
    TraceOnly,
    Measured,
}

fn import(projects: &Path, db: Option<&ClickHouse>, all: bool) -> Result<()> {
    let mut stored = HashMap::new();
    if let Some(db) = db.filter(|_| !all) {
        let ids = db.select(
            "SELECT request_id, toUInt8(usage_available) FROM chat.requests FINAL WHERE source='cursor' FORMAT TSV",
            &[],
        )?;
        for line in ids.lines() {
            let (id, state) = match line.split_once('\t') {
                Some((id, "0")) => (id, Stored::TraceOnly),
                Some((id, "1")) => (id, Stored::Measured),
                _ => bail!("invalid Cursor run state from ClickHouse"),
            };
            stored.insert(id.to_owned(), state);
        }
    }
    let mut recorder = Recorder::default();
    let mut errors = 0;
    for project in directories(projects)? {
        let sdk = project.join("sdk-agent-store");
        if !sdk.try_exists()? {
            continue;
        }
        for dir in directories(&sdk)? {
            let path = dir.join("index.db");
            if !path.try_exists()? {
                continue;
            }
            let runs = match pending(&path, &stored) {
                Ok(runs) => runs,
                Err(error) => {
                    errors += 1;
                    eprintln!("{}: {error:#}", path.display());
                    continue;
                }
            };
            for (id, run) in runs {
                match run.and_then(|run| record(&dir, &id, run, &mut recorder)) {
                    Ok(state) => {
                        stored.insert(id, state);
                    }
                    Err(error) => {
                        errors += 1;
                        eprintln!("{} {id}: {error:#}", path.display());
                    }
                }
                if recorder.tables.byte_len() >= 64 << 20 {
                    flush(db, &mut recorder)?;
                }
            }
        }
    }
    flush(db, &mut recorder)?;
    let action = if db.is_some() { "uploaded" } else { "found" };
    println!(
        "{} Cursor runs, {} nodes, {} blobs {action}",
        recorder.request_count, recorder.node_count, recorder.blob_count
    );
    ensure!(errors == 0, "{errors} Cursor import errors");
    Ok(())
}

fn flush(db: Option<&ClickHouse>, recorder: &mut Recorder) -> Result<()> {
    let tables = recorder.take();
    if let Some(db) = db {
        for (name, rows) in tables.in_order() {
            db.insert(name, rows)?;
        }
    }
    Ok(())
}

fn open(path: &Path) -> Result<Connection> {
    Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .wrap_err_with(|| format!("opening {}", path.display()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Usage {
    input_tokens: u64,
    output_tokens: u64,
    #[serde(default)]
    cache_read_tokens: u64,
    #[serde(default)]
    cache_write_tokens: u64,
    #[serde(default)]
    reasoning_tokens: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reference {
    blob_id: String,
}

#[derive(Message)]
struct Checkpoint {
    #[prost(bytes = "vec", repeated, tag = "1")]
    messages: Vec<Vec<u8>>,
}

fn messages(dir: &Path, agent: &str, reference: Reference) -> Result<Vec<Value>> {
    let hash = hex::encode(Sha256::digest(agent.as_bytes()));
    let store = open(&dir.join(format!("agents/agent-{hash}/store.db")))?;
    let mut stmt = store.prepare("SELECT data FROM blobs WHERE id=?")?;
    let mut blob = |id: String| -> Result<Vec<u8>> { Ok(stmt.query_row([id], |row| row.get(0))?) };
    let bytes = blob(reference.blob_id)?;
    let checkpoint = Checkpoint::decode(bytes.as_slice())?;
    checkpoint
        .messages
        .into_iter()
        .map(|key| {
            ensure!(key.len() == 32, "invalid message reference");
            Ok(serde_json::from_slice(&blob(hex::encode(key))?)?)
        })
        .collect()
}

// release the index read transaction before decoding checkpoints or waiting for ClickHouse
fn pending(path: &Path, stored: &HashMap<String, Stored>) -> Result<Vec<(String, Result<Run>)>> {
    let index = open(path)?;
    let mut stmt = index.prepare(
        "SELECT agent_id,run_id,turn_number,status,model,model_params_json,usage_json,
         started_at,coalesce(finished_at,cancelled_at,expired_at,updated_at),error_code,
         latest_checkpoint_ref_json,result FROM runs
         WHERE status IN ('FINISHED','CANCELLED','ERROR','EXPIRED') AND started_at IS NOT NULL
         ORDER BY agent_id,turn_number",
    )?;
    let mut rows = stmt.query([])?;
    let mut runs = Vec::new();
    while let Some(row) = rows.next()? {
        let id: String = row.get(1)?;
        match stored.get(&id) {
            Some(Stored::Measured) => continue,
            Some(Stored::TraceOnly) if matches!(row.get_ref(6)?, ValueRef::Null) => continue,
            _ => runs.push((id, Run::read(row))),
        }
    }
    Ok(runs)
}

enum Outcome {
    Finished {
        checkpoint: Reference,
        result: Option<String>,
    },
    Failed {
        status: String,
        checkpoint: Option<Reference>,
        error: String,
    },
}

struct Run {
    agent: String,
    turn: u32,
    model: String,
    params: Vec<Value>,
    usage: Option<Usage>,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    outcome: Outcome,
}

impl Run {
    fn read(row: &Row<'_>) -> Result<Self> {
        let status: String = row.get(3)?;
        let checkpoint = row
            .get::<_, Option<String>>(10)?
            .as_deref()
            .map(serde_json::from_str)
            .transpose()?;
        let outcome = match status.as_str() {
            "FINISHED" => Outcome::Finished {
                checkpoint: checkpoint.wrap_err("finished run has no checkpoint")?,
                result: row.get(11)?,
            },
            "CANCELLED" | "ERROR" | "EXPIRED" => Outcome::Failed {
                status,
                checkpoint,
                error: row.get::<_, Option<String>>(9)?.unwrap_or_default(),
            },
            _ => bail!("unexpected status {status}"),
        };
        Ok(Self {
            agent: row.get(0)?,
            turn: row.get(2)?,
            model: row.get(4)?,
            params: serde_json::from_str(
                row.get::<_, Option<String>>(5)?.as_deref().unwrap_or("[]"),
            )?,
            usage: row
                .get::<_, Option<String>>(6)?
                .as_deref()
                .map(serde_json::from_str)
                .transpose()?,
            start: row.get::<_, String>(7)?.parse()?,
            end: row.get::<_, String>(8)?.parse()?,
            outcome,
        })
    }
}

fn record(dir: &Path, id: &str, run: Run, recorder: &mut Recorder) -> Result<Stored> {
    let Run {
        agent,
        turn,
        model,
        params,
        usage,
        start,
        end,
        outcome,
    } = run;
    let effort = params
        .iter()
        .find(|p| {
            matches!(
                p["id"].as_str(),
                Some("reasoning" | "reasoning_effort" | "effort")
            )
        })
        .and_then(|p| p["value"].as_str())
        .unwrap_or_default();
    let failed = matches!(outcome, Outcome::Failed { .. });
    let (status, checkpoint, result, error) = match outcome {
        Outcome::Finished { checkpoint, result } => (
            "FINISHED".to_owned(),
            Some(checkpoint),
            result,
            String::new(),
        ),
        Outcome::Failed {
            status,
            checkpoint,
            error,
        } => (status, checkpoint, None, error),
    };
    let mut trace = checkpoint
        .map(|reference| messages(dir, &agent, reference))
        .transpose()?
        .unwrap_or_default();
    let answer = if !failed && trace.last().is_some_and(|m| m["role"] == "assistant") {
        trace.pop()
    } else {
        None
    };
    let mut history = Vec::new();
    let mut system = None;
    for msg in trace {
        let role = msg["role"]
            .as_str()
            .ok_or_else(|| eyre::eyre!("missing message role"))?;
        if role == "system" && system.is_none() && history.is_empty() {
            system = Some(Rc::new(Content::new(&msg["content"])));
        } else {
            push_message(&mut history, role.to_owned(), &msg);
        }
    }
    let session = Session {
        source: Source::Cursor,
        id: format!("cursor:{agent}"),
        parent_id: String::new(),
        auth_id: String::new(),
    };
    let call = Call {
        index: turn,
        request_id: id.to_owned(),
        ts_ms: start.timestamp_millis(),
        response_model: model.clone(),
        model,
        reasoning_effort: effort.to_owned(),
        failed,
        status_code: 0,
        error,
        latency_ms: (end - start).num_milliseconds(),
        ttft_ms: 0,
        input_tokens: usage.as_ref().map_or(0, |u| u.input_tokens),
        output_tokens: usage.as_ref().map_or(0, |u| u.output_tokens),
        cache_read_tokens: usage.as_ref().map_or(0, |u| u.cache_read_tokens),
        cache_write_tokens: usage.as_ref().map_or(0, |u| u.cache_write_tokens),
        reasoning_tokens: usage.as_ref().map_or(0, |u| u.reasoning_tokens),
        system,
        tools: None,
        history,
        params: canonical(
            &json!({"modelParams":params,"status":status,"usageAvailable":usage.is_some()}),
        ),
        response: if failed {
            String::new()
        } else {
            canonical(&json!({"message":answer,"result":result}))
        },
    };
    recorder.add(&session, &call, Request::new(&session, &call));
    Ok(if usage.is_some() {
        Stored::Measured
    } else {
        Stored::TraceOnly
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{
        matchers::{method, query_param_is_missing},
        Mock, MockServer, ResponseTemplate,
    };

    #[test]
    fn imports_one_finished_checkpoint_and_skips_stored_and_live_runs() -> Result<()> {
        let root = tempfile::tempdir()?;
        let dir = root.path().join("project/sdk-agent-store/workspace");
        let hash = hex::encode(Sha256::digest(b"agent-a"));
        let agent = dir.join(format!("agents/agent-{hash}"));
        fs::create_dir_all(&agent)?;
        let store = Connection::open(agent.join("store.db"))?;
        store.execute_batch("CREATE TABLE blobs(id TEXT PRIMARY KEY,data BLOB)")?;
        let mut checkpoint = Checkpoint::default();
        for (role, text) in [
            ("system", "guide"),
            ("user", "question"),
            ("assistant", "call"),
            ("tool", "result"),
            ("assistant", "reply"),
        ] {
            let data = serde_json::to_vec(&json!({"role":role,"content":text}))?;
            let id = Sha256::digest(&data).to_vec();
            store.execute(
                "INSERT INTO blobs VALUES(?,?)",
                rusqlite::params![hex::encode(&id), data],
            )?;
            checkpoint.messages.push(id);
        }
        store.execute(
            "INSERT INTO blobs VALUES('checkpoint',?)",
            [checkpoint.encode_to_vec()],
        )?;
        let index = Connection::open(dir.join("index.db"))?;
        index.execute_batch(r#"CREATE TABLE runs(agent_id,run_id,turn_number,status,model,model_params_json,usage_json,started_at,finished_at,cancelled_at,expired_at,updated_at,error_code,latest_checkpoint_ref_json,result);
        INSERT INTO runs VALUES('agent-a','run-a',1,'FINISHED','gemini-4-neon','[{"id":"reasoning_effort","value":"high"}]',
        '{"inputTokens":123,"outputTokens":12,"cacheReadTokens":100}','2026-10-01T00:00:00Z','2026-10-01T00:00:03Z',NULL,NULL,NULL,NULL,'{"blobId":"checkpoint"}','reply');
        INSERT INTO runs(run_id,status,started_at) VALUES('stored','FINISHED','x'),('live','RUNNING','x'),('missing','FINISHED','x');"#)?;
        let runtime = tokio::runtime::Runtime::new()?;
        let server = runtime.block_on(async {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(query_param_is_missing("query"))
                .respond_with(
                    ResponseTemplate::new(200).set_body_string("stored\t1\nmissing\t0\nrun-a\t0\n"),
                )
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .respond_with(ResponseTemplate::new(200))
                .mount(&server)
                .await;
            server
        });
        let db = ClickHouse::new(&server.uri(), "chat", "x")?;
        import(root.path(), Some(&db), false)?;
        let requests = runtime.block_on(server.received_requests()).unwrap();
        assert_eq!(requests.len(), 4);
        let nodes: Vec<Value> = serde_json::Deserializer::from_slice(&requests[2].body)
            .into_iter()
            .collect::<serde_json::Result<_>>()?;
        let row: Value = serde_json::from_slice(&requests[3].body)?;
        assert_eq!(nodes.len(), 3);
        assert_eq!(nodes[2]["role"], "tool");
        assert_eq!(nodes[2]["node"], row["leaf"]);
        assert_eq!(row["session_id"], "cursor:agent-a");
        assert_eq!(row["source"], "cursor");
        assert_eq!(row["request_id"], "run-a");
        assert_eq!(row["response_model"], "gemini-4-neon");
        assert_eq!(row["input_tokens"], 123);
        assert_eq!(row["cache_read_tokens"], 100);
        assert_eq!(row["reasoning_effort"], "high");
        assert_eq!(row["latency_ms"], 3000);
        let reply: Value = serde_json::from_str(row["response"].as_str().unwrap())?;
        assert_eq!(reply["message"]["content"], "reply");
        Ok(())
    }
}
