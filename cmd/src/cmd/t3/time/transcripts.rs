//! Prompts from the Claude Code transcripts and Codex rollouts on this
//! machine, which cover terminal sessions that bypass both T3 and the proxy

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime};

use chrono::{DateTime, TimeZone as _, Utc};
use eyre::Result;
use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use super::model::{
    prompts_with_replies, typed_block, typed_content, Agent, Conversation, Driver, KnownSession,
    Prompt, SessionId, Source, SourceData, Step, Window,
};
use crate::cmd::agy::conversation::Conversation as AgyConversation;
use crate::cmd::agy::proto::{Seconds, StepType};
use crate::cmd::t3::transcript::{
    claude_home, codex_home, read_lines, sorted_dirs, str_field, CODEX_TUI_ORIGINATORS,
};
use crate::fsutil;

/// Read Claude Code transcripts changed since the window opened, or `None`
/// when this machine has no Claude Code history
pub fn collect_claude(window: &Window) -> Result<Option<SourceData>> {
    let projects = claude_home()?.join("projects");
    if !projects.is_dir() {
        return Ok(None);
    }

    // subagent transcripts sit one level deeper and are not conversations
    // anyone typed into, so only each project's top-level files are read
    let files: Vec<PathBuf> = sorted_dirs(&projects)
        .iter()
        .flat_map(|dir| changed_since(dir, window, |name| name.ends_with(".jsonl")))
        .collect();

    Ok(Some(gather(parallel_map(&files, |path| {
        read_claude(path, window)
    }))))
}

/// Read Codex rollouts changed since the window opened, or `None` when this
/// machine has no Codex history
pub fn collect_codex(window: &Window) -> Result<Option<SourceData>> {
    let sessions = codex_home()?.join("sessions");
    if !sessions.is_dir() {
        return Ok(None);
    }

    // a resumed session appends to the rollout of the day it started, so every
    // day is listed and the file's mtime decides
    let mut files = Vec::new();
    for year in sorted_dirs(&sessions) {
        for month in sorted_dirs(&year) {
            for day in sorted_dirs(&month) {
                files.extend(changed_since(&day, window, |name| {
                    name.starts_with("rollout-") && name.ends_with(".jsonl")
                }));
            }
        }
    }

    Ok(Some(gather(parallel_map(&files, |path| {
        read_codex(path, window)
    }))))
}

/// Read standalone Antigravity CLI (`agy`) conversations changed since the
/// window opened, or `None` when this machine has no standalone `agy` history
pub fn collect_antigravity(window: &Window) -> Result<Option<SourceData>> {
    let cli_dir = fsutil::home_dir()?.join(".gemini/antigravity-cli");
    collect_antigravity_from(&cli_dir, window)
}

fn collect_antigravity_from(cli_dir: &Path, window: &Window) -> Result<Option<SourceData>> {
    let conversations = cli_dir.join("conversations");
    if !conversations.is_dir() {
        return Ok(None);
    }

    let files = changed_since(&conversations, window, |name| name.ends_with(".db"));
    let workspaces = antigravity_workspaces(&cli_dir.join("conversation_summaries.db"));

    Ok(Some(gather(parallel_map(&files, |path| {
        read_antigravity(path, window, &workspaces)
    }))))
}

fn antigravity_workspaces(path: &Path) -> HashMap<String, String> {
    if !path.is_file() {
        return HashMap::new();
    }

    let Ok(conn) = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) else {
        return HashMap::new();
    };
    let _ = conn.busy_timeout(Duration::from_secs(5));

    let Ok(mut stmt) = conn.prepare(
        "SELECT conversation_id, workspace_uris FROM conversation_summaries WHERE workspace_uris != ''",
    ) else {
        return HashMap::new();
    };

    let Ok(rows) = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    }) else {
        return HashMap::new();
    };

    let mut workspaces = HashMap::new();
    for row in rows.flatten() {
        let (id, uris) = row;
        if let Some(dir) = first_workspace_path(&uris) {
            workspaces.insert(id, dir);
        }
    }

    workspaces
}

fn first_workspace_path(uris_json: &str) -> Option<String> {
    let uris: Vec<String> = serde_json::from_str(uris_json).ok()?;
    uris.into_iter().find_map(|uri| {
        let path = uri.strip_prefix("file://").unwrap_or(&uri);
        (!path.is_empty()).then(|| percent_decode(path))
    })
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }

    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

fn agy_timestamp(seconds: Seconds) -> Option<DateTime<Utc>> {
    Utc.timestamp_millis_opt(seconds.millis()).single()
}

fn read_antigravity(
    path: &Path,
    window: &Window,
    workspaces: &HashMap<String, String>,
) -> Option<Transcript> {
    let conversation = AgyConversation::load(path).ok()?;
    if conversation.id.is_empty() || conversation.parent_id.is_some() {
        return None;
    }

    let mut steps = Vec::new();
    for step in conversation.steps.values() {
        let metadata = step.metadata.as_ref();
        match StepType::from_i32(step.r#type) {
            Some(StepType::UserInput) => {
                let input = step.user_input.as_ref()?;
                let text = if input.user_response.is_empty() {
                    &input.query
                } else {
                    &input.user_response
                };
                if !typed_block(text) {
                    continue;
                }

                if let Some(at) = metadata
                    .and_then(|m| m.created_at.or(m.completed_at))
                    .and_then(agy_timestamp)
                {
                    steps.push(Step { at, prompt: true });
                }
            }
            Some(StepType::PlannerResponse) => {
                if let Some(at) = metadata
                    .and_then(|m| m.completed_at.or(m.created_at))
                    .and_then(agy_timestamp)
                {
                    steps.push(Step { at, prompt: false });
                }
            }
            _ => {}
        }
    }

    let place = workspaces.get(&conversation.id).map(String::as_str);
    let session = SessionId {
        agent: Agent::Antigravity,
        id: conversation.id,
    };

    Some(Transcript {
        prompts: prompts_with_replies(
            &steps,
            window,
            &Conversation::Session(session.clone()),
            Source::Antigravity,
            place,
        ),
        session: KnownSession {
            session,
            driver: Driver::Terminal,
        },
    })
}

/// One transcript's session and the prompts typed in it
struct Transcript {
    session: KnownSession,
    prompts: Vec<Prompt>,
}

fn gather(transcripts: Vec<Transcript>) -> SourceData {
    let mut data = SourceData::default();
    for transcript in transcripts {
        data.prompts.extend(transcript.prompts);
        data.sessions.push(transcript.session);
    }

    data
}

fn changed_since(dir: &Path, window: &Window, keep: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };

    let since = SystemTime::from(window.since);
    entries
        .flatten()
        .filter(|entry| entry.file_name().to_str().is_some_and(&keep))
        .filter(|entry| {
            entry
                .metadata()
                .and_then(|meta| meta.modified())
                .is_ok_and(|modified| modified >= since)
        })
        .map(|entry| entry.path())
        .collect()
}

/// Parse files across threads; sizes vary widely, so each worker pulls the
/// next file instead of taking a fixed share
fn parallel_map<T: Send>(paths: &[PathBuf], read: impl Fn(&Path) -> Option<T> + Sync) -> Vec<T> {
    let workers = std::thread::available_parallelism()
        .map_or(4, std::num::NonZero::get)
        .min(paths.len());

    let next = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut found = Vec::new();
                    while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                        found.extend(read(path));
                    }

                    found
                })
            })
            .collect();

        handles
            .into_iter()
            .flat_map(|handle| handle.join().unwrap_or_default())
            .collect()
    })
}

fn timestamp(record: &Value) -> Option<DateTime<Utc>> {
    let text = str_field(record, "timestamp")?;
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

fn flag(record: &Value, key: &str) -> bool {
    record.get(key).and_then(Value::as_bool) == Some(true)
}

fn read_claude(path: &Path, window: &Window) -> Option<Transcript> {
    let mut id = None;
    let mut cwd = None;
    let mut entrypoint = None;
    let mut steps = Vec::new();

    for record in read_lines(path).ok()? {
        if id.is_none() {
            id = str_field(&record, "sessionId").map(str::to_owned);
        }

        if cwd.is_none() {
            cwd = str_field(&record, "cwd").map(str::to_owned);
        }

        if entrypoint.is_none() {
            entrypoint = str_field(&record, "entrypoint").map(str::to_owned);
        }

        // T3 and other SDK hosts write transcripts too, and only the terminal
        // UI is someone typing straight into Claude Code. Those transcripts
        // are most of the history by size, so reading stops once one shows
        if let (Some(id), Some(entrypoint)) = (&id, &entrypoint) {
            if entrypoint != "cli" {
                return Some(automated(SessionId {
                    agent: Agent::Claude,
                    id: id.clone(),
                }));
            }
        }

        let Some(at) = timestamp(&record) else {
            continue;
        };

        let kind = str_field(&record, "type");
        let prompt = kind == Some("user")
            && !flag(&record, "isSidechain")
            && !flag(&record, "isMeta")
            && !flag(&record, "isCompactSummary")
            && record
                .pointer("/message/content")
                .is_some_and(typed_content);

        // only the agent's own output ends a reply; tool results, snapshots,
        // and system records land around a prompt as well
        if prompt || kind == Some("assistant") {
            steps.push(Step { at, prompt });
        }
    }

    let session = SessionId {
        agent: Agent::Claude,
        id: id?,
    };

    // a transcript that never names its entrypoint predates the field, and
    // only terminal sessions wrote transcripts then
    Some(Transcript {
        prompts: prompts_with_replies(
            &steps,
            window,
            &Conversation::Session(session.clone()),
            Source::ClaudeCode,
            cwd.as_deref(),
        ),
        session: KnownSession {
            session,
            driver: Driver::Terminal,
        },
    })
}

fn automated(session: SessionId) -> Transcript {
    Transcript {
        session: KnownSession {
            session,
            driver: Driver::Automated,
        },
        prompts: Vec::new(),
    }
}

/// Whether a rollout record is the agent's own output, which ends a reply;
/// turn context and the instructions sent with each prompt land next to the
/// prompt and say nothing about when the agent finished
fn codex_output(record: &Value, payload: &Value) -> bool {
    match str_field(record, "type") {
        Some("response_item") => !matches!(
            str_field(payload, "role"),
            Some("user" | "developer" | "system")
        ),
        Some("event_msg") => matches!(
            str_field(payload, "type"),
            Some("agent_message" | "task_complete")
        ),
        _ => false,
    }
}

fn read_codex(path: &Path, window: &Window) -> Option<Transcript> {
    let mut records = read_lines(path).ok()?;
    let meta = records.next()?;
    let meta = meta.get("payload")?;
    let session = SessionId {
        agent: Agent::Codex,
        id: str_field(meta, "id")?.to_owned(),
    };

    let cwd = str_field(meta, "cwd").map(str::to_owned);
    // a subagent's source is an object naming its parent, so only a plain
    // "cli" source or a terminal originator marks a session someone typed into
    let terminal = matches!(
        str_field(meta, "originator"),
        Some(originator) if CODEX_TUI_ORIGINATORS.contains(&originator)
    ) || str_field(meta, "source") == Some("cli");

    if !terminal {
        return Some(automated(session));
    }

    // newer rollouts mark typed prompts with a user_message event; older ones
    // only record the model input item, so that is the fallback
    let mut events = Vec::new();
    let mut items = Vec::new();
    for record in records {
        let Some(at) = timestamp(&record) else {
            continue;
        };

        let payload = record.get("payload").unwrap_or(&Value::Null);
        let event = str_field(&record, "type") == Some("event_msg")
            && str_field(payload, "type") == Some("user_message");
        let item = str_field(&record, "type") == Some("response_item")
            && str_field(payload, "type") == Some("message")
            && str_field(payload, "role") == Some("user")
            && payload.get("content").is_some_and(typed_content);

        if event || codex_output(&record, payload) {
            events.push(Step { at, prompt: event });
        }

        if item || codex_output(&record, payload) {
            items.push(Step { at, prompt: item });
        }
    }

    let steps = match events.iter().any(|step| step.prompt) {
        true => events,
        false => items,
    };

    Some(Transcript {
        prompts: prompts_with_replies(
            &steps,
            window,
            &Conversation::Session(session.clone()),
            Source::Codex,
            cwd.as_deref(),
        ),
        session: KnownSession {
            session,
            driver: Driver::Terminal,
        },
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_codex_reply_ends_at_the_agents_last_output() {
        let at = |minute: u32| Utc.with_ymd_and_hms(2026, 11, 2, 10, minute, 0).unwrap();
        let stamp = |minute: u32| at(minute).to_rfc3339();
        let records = [
            json!({"type": "session_meta", "timestamp": stamp(0),
                "payload": {"id": "s1", "cwd": "/home/user/code/app", "source": "cli"}}),
            json!({"type": "event_msg", "timestamp": stamp(1),
                "payload": {"type": "user_message", "message": "fix the bug"}}),
            json!({"type": "response_item", "timestamp": stamp(3),
                "payload": {"type": "message", "role": "assistant", "content": []}}),
            // setup Codex writes just before the next prompt
            json!({"type": "turn_context", "timestamp": stamp(9), "payload": {}}),
            json!({"type": "event_msg", "timestamp": stamp(9),
                "payload": {"type": "user_message", "message": "now the tests"}}),
        ];

        let file = tempfile::NamedTempFile::new().unwrap();
        let lines: Vec<String> = records.iter().map(Value::to_string).collect();
        std::fs::write(file.path(), lines.join("\n")).unwrap();

        let window = Window {
            since: at(0),
            until: at(30),
        };
        let transcript = read_codex(file.path(), &window).unwrap();
        let got: Vec<_> = transcript
            .prompts
            .iter()
            .map(|prompt| (prompt.at, prompt.reply_done))
            .collect();

        assert_eq!(got, [(at(1), Some(at(3))), (at(9), None)]);
    }

    #[test]
    fn collects_standalone_antigravity_prompts_and_skips_subagents() {
        use prost::Message as _;

        use crate::cmd::agy::proto::{
            PlannerResponse, Step as AgyStep, StepMetadata, TrajectoryMetadata, UserInput,
        };

        let dir = tempfile::tempdir().unwrap();
        let conversations = dir.path().join("conversations");
        std::fs::create_dir(&conversations).unwrap();

        let summaries = Connection::open(dir.path().join("conversation_summaries.db")).unwrap();
        summaries
            .execute(
                "CREATE TABLE conversation_summaries (conversation_id TEXT PRIMARY KEY, workspace_uris TEXT NOT NULL)",
                [],
            )
            .unwrap();
        summaries
            .execute(
                "INSERT INTO conversation_summaries VALUES ('c1', '[\"file:///Users/me/code/my%20app\"]')",
                [],
            )
            .unwrap();

        let now = Utc::now();
        let t1 = now - chrono::Duration::minutes(10);
        let t2 = now - chrono::Duration::minutes(8);
        let t3 = now - chrono::Duration::minutes(4);
        let secs = |at: DateTime<Utc>| Seconds {
            seconds: at.timestamp(),
            nanos: 0,
        };

        let write_db = |name: &str, parent: &str, steps: &[(u32, AgyStep)]| {
            let db = Connection::open(conversations.join(format!("{name}.db"))).unwrap();
            db.execute_batch(
                "CREATE TABLE trajectory_metadata_blob (data BLOB);
                 CREATE TABLE steps (idx INTEGER PRIMARY KEY, step_payload BLOB, metadata BLOB);
                 CREATE TABLE gen_metadata (idx INTEGER PRIMARY KEY, data BLOB);",
            )
            .unwrap();
            if !parent.is_empty() {
                let meta = TrajectoryMetadata {
                    parent_conversation_id: parent.to_owned(),
                };
                db.execute(
                    "INSERT INTO trajectory_metadata_blob VALUES (?1)",
                    [meta.encode_to_vec()],
                )
                .unwrap();
            }
            for (idx, step) in steps {
                db.execute(
                    "INSERT INTO steps VALUES (?1, ?2, NULL)",
                    rusqlite::params![idx, step.encode_to_vec()],
                )
                .unwrap();
            }
        };

        write_db(
            "c1",
            "",
            &[
                (
                    0,
                    AgyStep {
                        r#type: 14,
                        metadata: Some(StepMetadata {
                            created_at: Some(secs(t1)),
                            ..Default::default()
                        }),
                        user_input: Some(UserInput {
                            query: "fix the resolver".to_owned(),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                ),
                (
                    1,
                    AgyStep {
                        r#type: 15,
                        metadata: Some(StepMetadata {
                            completed_at: Some(secs(t2)),
                            ..Default::default()
                        }),
                        planner_response: Some(PlannerResponse {
                            response: "done".to_owned(),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                ),
                (
                    2,
                    AgyStep {
                        r#type: 14,
                        metadata: Some(StepMetadata {
                            created_at: Some(secs(t3)),
                            ..Default::default()
                        }),
                        user_input: Some(UserInput {
                            query: "now run tests".to_owned(),
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                ),
            ],
        );

        // subagent conversation must be skipped
        write_db(
            "sub1",
            "c1",
            &[(
                0,
                AgyStep {
                    r#type: 14,
                    metadata: Some(StepMetadata {
                        created_at: Some(secs(t1)),
                        ..Default::default()
                    }),
                    user_input: Some(UserInput {
                        query: "subagent prompt".to_owned(),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
            )],
        );

        let window = Window {
            since: now - chrono::Duration::hours(1),
            until: now + chrono::Duration::minutes(5),
        };
        let data = collect_antigravity_from(dir.path(), &window)
            .unwrap()
            .unwrap();

        assert_eq!(data.sessions.len(), 1);
        assert_eq!(data.sessions[0].session.agent, Agent::Antigravity);
        assert_eq!(data.sessions[0].session.id, "c1");
        assert_eq!(data.prompts.len(), 2);
        assert_eq!(
            data.prompts[0].place.as_deref(),
            Some("/Users/me/code/my app")
        );
        assert_eq!(data.prompts[0].at.timestamp(), t1.timestamp());
        assert_eq!(
            data.prompts[0].reply_done.map(|at| at.timestamp()),
            Some(t2.timestamp())
        );
        assert_eq!(data.prompts[1].at.timestamp(), t3.timestamp());
        assert_eq!(data.prompts[1].reply_done, None);
    }
}
