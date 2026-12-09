//! Builds small conversation databases the way agy lays them out, and checks the rows they become

use super::calls::{self, Stats};
use super::conversation::{login_account, Conversation};
use super::proto::{
    ChatModel, Checkpoint, ErrorDetails, ErrorMessage, GeneratorMetadata, Generic, GenericResult,
    PlannerResponse, Seconds, Step, StepMetadata, ToolCall, ToolDefinition, TrajectoryMetadata,
    Usage, UserInput,
};
use super::quota;
use super::rows::{Recorder, Request, Session};
use super::state::State;
use super::tier;
use super::{finish_dump, import, import_changed, start_dump, ConnectionArgs, ImportArgs, Sink};
use prost::Message;
use rusqlite::Connection;
use serde_json::Value;

const USER_INPUT: i32 = 14;
const PLANNER_RESPONSE: i32 = 15;
const ERROR_MESSAGE: i32 = 17;
const CHECKPOINT: i32 = 23;
const GENERIC: i32 = 132;

fn at(seconds: i64) -> Option<Seconds> {
    Some(Seconds {
        seconds: 1_795_700_000 + seconds,
        nanos: 0,
    })
}

fn step(kind: i32, created: i64) -> Step {
    Step {
        r#type: kind,
        metadata: Some(StepMetadata {
            created_at: at(created),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn read_file_call() -> ToolCall {
    ToolCall {
        id: "c1".into(),
        name: "read_file".into(),
        arguments_json: r#"{"Path":"/x"}"#.into(),
        ..Default::default()
    }
}

/// user input, a tool call and its result, a hidden error, a checkpoint, then the final answer;
/// the calls are one that made the tool call, one that hit a quota, and the one after the
/// checkpoint, which is the only one Antigravity kept the system prompt and tools on
fn write_conversation(path: &std::path::Path) {
    let db = Connection::open(path).unwrap();
    db.execute_batch(
        "CREATE TABLE steps (idx integer PRIMARY KEY, step_type integer, metadata blob, step_payload blob);
         CREATE TABLE gen_metadata (idx integer PRIMARY KEY, data blob);
         CREATE TABLE trajectory_metadata_blob (id text PRIMARY KEY, data blob);",
    )
    .unwrap();

    let parent = TrajectoryMetadata {
        parent_conversation_id: "parent-1".into(),
    };
    db.execute(
        "INSERT INTO trajectory_metadata_blob VALUES ('main', ?1)",
        [parent.encode_to_vec()],
    )
    .unwrap();

    let mut user = step(USER_INPUT, 0);
    user.user_input = Some(UserInput {
        user_response: "read /x".into(),
        ..Default::default()
    });

    let mut tool_use = step(PLANNER_RESPONSE, 10);
    tool_use.planner_response = Some(PlannerResponse {
        thinking: "need the file".into(),
        tool_calls: vec![read_file_call()],
        stop_reason: 2,
        ..Default::default()
    });

    let mut tool_result = step(GENERIC, 20);
    tool_result.metadata.as_mut().unwrap().tool_call = Some(read_file_call());
    tool_result.generic = Some(Generic {
        result: Some(GenericResult {
            result: "contents of x".into(),
            ..Default::default()
        }),
    });

    let mut quota = step(ERROR_MESSAGE, 30);
    quota.error_message = Some(ErrorMessage {
        error: Some(ErrorDetails {
            model_error_message: "quota".into(),
            ..Default::default()
        }),
        should_show_model: false,
    });

    let mut checkpoint = step(CHECKPOINT, 40);
    checkpoint.checkpoint = Some(Checkpoint {
        session_summary: "read x for the user".into(),
        ..Default::default()
    });

    let mut answer = step(PLANNER_RESPONSE, 50);
    answer.planner_response = Some(PlannerResponse {
        response: "x holds contents".into(),
        ..Default::default()
    });

    for (idx, step) in [user, tool_use, tool_result, quota, checkpoint, answer]
        .iter()
        .enumerate()
    {
        db.execute(
            "INSERT INTO steps (idx, step_type, step_payload) VALUES (?1, ?2, ?3)",
            rusqlite::params![idx as i64, step.r#type, step.encode_to_vec()],
        )
        .unwrap();
    }

    let usage = Usage {
        input_tokens: 10,
        output_tokens: 5,
        cache_read_tokens: 90,
        thinking_output_tokens: 2,
        response_id: "r1".into(),
        ..Default::default()
    };

    let first = GeneratorMetadata {
        chat_model: Some(ChatModel {
            usage: Some(usage.clone()),
            time_to_first_token: Some(Seconds {
                seconds: 1,
                nanos: 0,
            }),
            streaming_duration: Some(Seconds {
                seconds: 2,
                nanos: 500_000_000,
            }),
            response_model: "gemini-4-neon".into(),
            model_display_name: "Gemini 4 Neon (High)".into(),
            ..Default::default()
        }),
        step_indices: vec![1],
        ..Default::default()
    };

    let failed = GeneratorMetadata {
        chat_model: Some(ChatModel {
            model_display_name: "Gemini 4 Neon (High)".into(),
            ..Default::default()
        }),
        error: "transport error (ResourceExhausted, HTTP 429): Individual quota reached".into(),
        ..Default::default()
    };

    let last = GeneratorMetadata {
        chat_model: Some(ChatModel {
            system_prompt: "You are Antigravity".into(),
            usage: Some(usage),
            tools: vec![ToolDefinition {
                name: "read_file".into(),
                description: "Read a file".into(),
                json_schema_string: r#"{"type":"object"}"#.into(),
            }],
            response_model: "gemini-4-neon".into(),
            model_display_name: "Gemini 4 Neon (Medium)".into(),
            ..Default::default()
        }),
        step_indices: vec![5],
        ..Default::default()
    };

    for (idx, call) in [first, failed, last].iter().enumerate() {
        db.execute(
            "INSERT INTO gen_metadata VALUES (?1, ?2)",
            rusqlite::params![idx as i64, call.encode_to_vec()],
        )
        .unwrap();
    }
}

fn ndjson(bytes: &[u8]) -> Vec<Value> {
    std::str::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn rebuilds_calls_from_steps() {
    // T3 keeps the Antigravity login beside the conversations directory
    let app = tempfile::tempdir().unwrap();
    let dir = app.path().join("conversations");
    std::fs::create_dir(&dir).unwrap();
    let login = r#"{"auth_method":"oauth","id_token_email":"me@example.com","token":{}}"#;
    std::fs::write(app.path().join("antigravity-oauth-token"), login).unwrap();
    let path = dir.join("cascade-1.db");
    write_conversation(&path);

    let conversation = Conversation::load(&path).unwrap();
    assert_eq!(conversation.parent_id.as_deref(), Some("parent-1"));

    let mut stats = Stats::default();
    let mut recorder = Recorder::default();
    let session = Session::new(&conversation, login_account(&dir));
    assert_eq!(session.parent_id, "antigravity:parent-1");
    assert_eq!(session.auth_id, "gemini-8c2a47d3-me@example.com.json");
    for call in calls::calls(&conversation, &mut stats) {
        let request = Request::new(&session, &call);
        recorder.add(&session, &call, request);
    }

    let tables = recorder.take();
    let requests = ndjson(&tables.requests);
    let nodes = ndjson(&tables.nodes);
    let blobs = ndjson(&tables.blobs);
    assert_eq!(requests.len(), 3);
    assert_eq!(stats.failed_calls, 1);

    // the first call sees the user's message; tokens count cache reads inside the prompt
    let first = &requests[0];
    assert_eq!(first["request_id"], "cascade-1:0");
    assert_eq!(first["ts"], "2026-11-26 13:33:30.000");
    assert_eq!(first["message_count"], 1);
    assert_eq!(first["input_tokens"], 100);
    assert_eq!(first["cache_read_tokens"], 90);
    assert_eq!(first["reasoning_tokens"], 2);
    assert_eq!(first["reasoning_effort"], "high");
    assert_eq!(
        (first["ttft_ms"].clone(), first["latency_ms"].clone()),
        (1000.into(), 3500.into())
    );
    let response: Value = serde_json::from_str(first["response"].as_str().unwrap()).unwrap();
    let parts = &response["candidates"][0]["content"]["parts"];
    assert_eq!(
        parts[0],
        serde_json::json!({"text": "need the file", "thought": true})
    );
    assert_eq!(parts[1]["functionCall"]["args"]["Path"], "/x");

    // the failed call follows the tool result and takes the time of the error step after it
    let failed = &requests[1];
    assert_eq!(failed["failed"], true);
    assert_eq!(failed["status_code"], 429);
    assert_eq!(failed["message_count"], 3);
    assert_eq!(failed["ts"], "2026-11-26 13:33:50.000");
    assert_eq!(failed["response"], "");

    // after the checkpoint, the history is the summary alone, and the hidden error never shows
    let last = &requests[2];
    assert_eq!(last["message_count"], 1);
    assert_eq!(last["reasoning_effort"], "medium");
    let summary = nodes
        .iter()
        .find(|node| node["node"] == last["leaf"])
        .unwrap();
    assert_eq!(summary["parent"], "");
    let content = blobs
        .iter()
        .find(|blob| blob["hash"] == summary["message"])
        .unwrap();
    assert!(content["content"]
        .as_str()
        .unwrap()
        .contains("read x for the user"));

    // the newest call's system prompt and tools are given to every call
    assert!(requests
        .iter()
        .all(|request| request["system"] == last["system"] && last["system"] != ""));
    assert!(requests
        .iter()
        .all(|request| request["tools"] == last["tools"] && last["tools"] != ""));

    // user, model, tool result, then the summary that starts over
    let roles: Vec<&str> = nodes
        .iter()
        .map(|node| node["role"].as_str().unwrap())
        .collect();
    assert_eq!(roles, ["user", "model", "user", "user"]);
    let tool = blobs
        .iter()
        .find(|blob| {
            blob["content"]
                .as_str()
                .unwrap()
                .contains("functionResponse")
        })
        .unwrap();
    assert!(tool["content"]
        .as_str()
        .unwrap()
        .contains(r#""output":"contents of x""#));
}

/// A first call that hits a quota still saw the user's message, and a retry that fails too saw
/// the retry's message and takes the time of its own error notice
#[test]
fn failed_calls_see_their_input() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cascade-2.db");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "CREATE TABLE steps (idx integer PRIMARY KEY, step_type integer, metadata blob, step_payload blob);
         CREATE TABLE gen_metadata (idx integer PRIMARY KEY, data blob);
         CREATE TABLE trajectory_metadata_blob (id text PRIMARY KEY, data blob);",
    )
    .unwrap();

    let mut user = step(USER_INPUT, 0);
    user.user_input = Some(UserInput {
        user_response: "hi".into(),
        ..Default::default()
    });
    let quota = step(ERROR_MESSAGE, 5);
    let mut retry = step(USER_INPUT, 60);
    retry.user_input = Some(UserInput {
        user_response: "try again".into(),
        ..Default::default()
    });
    let quota_again = step(ERROR_MESSAGE, 65);
    for (idx, step) in [user, quota, retry, quota_again].iter().enumerate() {
        db.execute(
            "INSERT INTO steps (idx, step_type, step_payload) VALUES (?1, ?2, ?3)",
            rusqlite::params![idx as i64, step.r#type, step.encode_to_vec()],
        )
        .unwrap();
    }

    let failed = GeneratorMetadata {
        error: "transport error (ResourceExhausted, HTTP 429): Individual quota reached".into(),
        ..Default::default()
    };
    for idx in [0i64, 1] {
        db.execute(
            "INSERT INTO gen_metadata VALUES (?1, ?2)",
            rusqlite::params![idx, failed.encode_to_vec()],
        )
        .unwrap();
    }
    drop(db);

    let conversation = Conversation::load(&path).unwrap();
    let calls = calls::calls(&conversation, &mut Stats::default());
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].history.len(), 1);
    assert_eq!(calls[0].history[0].role, "user");
    assert_eq!(calls[0].ts_ms, 1_795_700_005_000);
    assert_eq!(calls[1].history.len(), 2);
    assert!(calls[1].history[1].message.text.contains("try again"));
    assert_eq!(calls[1].ts_ms, 1_795_700_065_000);
}

/// Antigravity cuts an older checkpoint down to its metadata once newer ones exist, keeps the
/// system prompt and tools only on the newest call, and adds calls as the conversation goes on
fn age_conversation(path: &std::path::Path) {
    let db = Connection::open(path).unwrap();
    db.execute(
        "UPDATE steps SET step_payload = ?1 WHERE idx = 4",
        [step(CHECKPOINT, 40).encode_to_vec()],
    )
    .unwrap();

    let mut thanks = step(USER_INPUT, 60);
    thanks.user_input = Some(UserInput {
        user_response: "thanks".into(),
        ..Default::default()
    });
    let mut welcome = step(PLANNER_RESPONSE, 70);
    welcome.planner_response = Some(PlannerResponse {
        response: "you are welcome".into(),
        ..Default::default()
    });
    for (idx, step) in [(6i64, thanks), (7, welcome)] {
        db.execute(
            "INSERT INTO steps (idx, step_type, step_payload) VALUES (?1, ?2, ?3)",
            rusqlite::params![idx, step.r#type, step.encode_to_vec()],
        )
        .unwrap();
    }

    let stripped = GeneratorMetadata {
        chat_model: Some(ChatModel {
            response_model: "gemini-4-neon".into(),
            model_display_name: "Gemini 4 Neon (Medium)".into(),
            ..Default::default()
        }),
        step_indices: vec![5],
        ..Default::default()
    };
    db.execute(
        "UPDATE gen_metadata SET data = ?1 WHERE idx = 2",
        [stripped.encode_to_vec()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO gen_metadata VALUES (3, ?1)",
        [newest_call(5).encode_to_vec()],
    )
    .unwrap();
}

fn newest_call(output_tokens: u64) -> GeneratorMetadata {
    GeneratorMetadata {
        chat_model: Some(ChatModel {
            system_prompt: "You are Antigravity, version 2".into(),
            usage: Some(Usage {
                input_tokens: 20,
                output_tokens,
                ..Default::default()
            }),
            response_model: "gemini-4-neon".into(),
            model_display_name: "Gemini 4 Neon (Medium)".into(),
            ..Default::default()
        }),
        step_indices: vec![7],
        ..Default::default()
    }
}

/// One upload pass with a fresh recorder, as a newly started watcher makes, returning the request
/// rows it sent
fn upload_pass(db: &std::path::Path, state_path: &std::path::Path) -> Vec<Value> {
    let out = tempfile::tempdir().unwrap();
    let mut state = State::load(state_path).unwrap();
    start_dump(out.path()).unwrap();
    let sink = Sink::Dump(out.path().to_owned());
    let files = [db.to_owned()];
    import_changed(
        &files,
        1,
        &sink,
        super::Stored::Ask,
        &mut state,
        Some(state_path),
        &mut Recorder::default(),
    )
    .unwrap();
    finish_dump(out.path()).unwrap();

    ndjson(&std::fs::read(out.path().join("requests.ndjson")).unwrap())
}

fn request_ids(rows: &[Value]) -> Vec<&str> {
    rows.iter()
        .map(|row| row["request_id"].as_str().unwrap())
        .collect()
}

/// Each pass of a fresh watcher sends only calls no earlier pass sent, and the newest call again
/// once its row changed, even though Antigravity's edits change how older calls rebuild
#[test]
fn a_fresh_watcher_sends_only_unsent_calls() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("cascade-1.db");
    let state_path = dir.path().join("state/uploaded.json");
    write_conversation(&db);

    let first = upload_pass(&db, &state_path);
    assert_eq!(
        request_ids(&first),
        ["cascade-1:0", "cascade-1:1", "cascade-1:2"]
    );

    age_conversation(&db);
    let second = upload_pass(&db, &state_path);
    assert_eq!(request_ids(&second), ["cascade-1:3"]);
    // the summary the pruned checkpoint stood for, the answer, then the user's thanks
    assert_eq!(second[0]["message_count"], 3);

    let db_conn = Connection::open(&db).unwrap();
    db_conn
        .execute(
            "UPDATE gen_metadata SET data = ?1 WHERE idx = 3",
            [newest_call(6).encode_to_vec()],
        )
        .unwrap();
    drop(db_conn);
    let third = upload_pass(&db, &state_path);
    assert_eq!(request_ids(&third), ["cascade-1:3"]);
    assert_eq!(third[0]["output_tokens"], 6);

    // a write that changes the database but no call, such as a step agy is still filling in
    let db_conn = Connection::open(&db).unwrap();
    db_conn
        .execute_batch("CREATE TABLE unrelated (x integer)")
        .unwrap();
    drop(db_conn);
    assert!(upload_pass(&db, &state_path).is_empty());
}

/// A state file from before calls were recorded makes an upload ask ClickHouse which calls it
/// holds, rather than send every call of a changed conversation again
#[test]
fn an_upload_without_call_records_skips_calls_clickhouse_holds() {
    use wiremock::matchers::{body_string, header, method, query_param_is_missing};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let runtime = tokio::runtime::Runtime::new().unwrap();
    let server = runtime.block_on(async {
        let server = MockServer::start().await;
        // ClickHouse refuses a POST without a Content-Length, so the query must travel as a body,
        // and only there, since ClickHouse joins a URL query and a body into one
        Mock::given(method("POST"))
            .and(query_param_is_missing("query"))
            .and(body_string(super::STORED_CALLS))
            .and(header(
                "content-length",
                super::STORED_CALLS.len().to_string().as_str(),
            ))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_string("antigravity:cascade-1\t1\nantigravity:other\t9\n"),
            )
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        server
    });
    let clickhouse = super::clickhouse::ClickHouse::new(&server.uri(), "chat", "x").unwrap();

    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("cascade-1.db");
    write_conversation(&db);
    let mut state = State::default();
    import_changed(
        &[db],
        1,
        &Sink::Upload(&clickhouse),
        super::Stored::Ask,
        &mut state,
        None,
        &mut Recorder::default(),
    )
    .unwrap();

    let inserted_requests = || {
        runtime
            .block_on(server.received_requests())
            .unwrap()
            .iter()
            .filter(|request| {
                request
                    .url
                    .query_pairs()
                    .any(|(_, value)| value.contains("INSERT INTO chat.requests"))
            })
            .flat_map(|request| ndjson(&request.body))
            .collect::<Vec<Value>>()
    };
    assert_eq!(request_ids(&inserted_requests()), ["cascade-1:2"]);

    // --all sends every call whatever the tables hold
    import_changed(
        &[dir.path().join("cascade-1.db")],
        1,
        &Sink::Upload(&clickhouse),
        super::Stored::Ignore,
        &mut State::default(),
        None,
        &mut Recorder::default(),
    )
    .unwrap();
    assert_eq!(
        request_ids(&inserted_requests()),
        ["cascade-1:2", "cascade-1:0", "cascade-1:1", "cascade-1:2"]
    );
}

/// ClickHouse closes an idle connection after its keep_alive_timeout, which the client's
/// runtime never sees between requests, so each request must open its own connection rather than
/// write to a pooled one the server may have closed
#[test]
fn each_clickhouse_request_opens_its_own_connection() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    // the connection each request arrived on, by the order the server accepted it
    let served = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&served);
    std::thread::spawn(move || {
        for (connection, stream) in listener.incoming().enumerate() {
            let Ok(stream) = stream else { break };
            let log = Arc::clone(&log);
            // answer every request on the connection and keep it open, as ClickHouse does until
            // its keep_alive_timeout
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut writer = stream;
                loop {
                    let mut length = 0;
                    loop {
                        let mut line = String::new();
                        if reader.read_line(&mut line).unwrap_or(0) == 0 {
                            return;
                        }
                        if line == "\r\n" {
                            break;
                        }
                        if let Some((name, value)) = line.split_once(':') {
                            if name.eq_ignore_ascii_case("content-length") {
                                length = value.trim().parse().unwrap();
                            }
                        }
                    }
                    let mut body = vec![0; length];
                    reader.read_exact(&mut body).unwrap();
                    log.lock().unwrap().push(connection);
                    writer
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: keep-alive\r\n\r\nok")
                        .unwrap();
                }
            });
        }
    });

    let clickhouse =
        super::clickhouse::ClickHouse::new(&format!("http://{address}"), "chat", "x").unwrap();
    assert_eq!(clickhouse.select("SELECT 1", &[]).unwrap(), "ok");
    clickhouse.insert("requests", b"{}\n").unwrap();
    // counting accepts alone would pass a pool that opened a spare connection but reused the
    // first, so check which connection served each request
    assert_eq!(*served.lock().unwrap(), [0, 1]);
}

#[test]
fn a_pruned_checkpoint_still_starts_the_history_over() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cascade-1.db");
    write_conversation(&path);
    age_conversation(&path);

    let conversation = Conversation::load(&path).unwrap();
    let calls = calls::calls(&conversation, &mut Stats::default());
    let after_checkpoint = calls.iter().find(|call| call.index == 2).unwrap();
    assert_eq!(after_checkpoint.history.len(), 1);
    assert_eq!(
        after_checkpoint.history[0].message.text,
        r#"{"parts":[{"omitted":{"checkpoint_summary":true}}],"role":"user"}"#
    );
}

/// A dump that fails leaves the earlier dump's files as they were
#[test]
fn a_failed_dump_keeps_the_earlier_one() {
    let home = tempfile::tempdir().unwrap();
    let conversations = home.path().join("conversations");
    std::fs::create_dir(&conversations).unwrap();
    write_conversation(&conversations.join("cascade-1.db"));
    std::fs::write(conversations.join("broken.db"), "not a database").unwrap();
    let dump = home.path().join("dump");
    std::fs::create_dir(&dump).unwrap();
    std::fs::write(dump.join("requests.ndjson"), "earlier\n").unwrap();
    let args = ImportArgs {
        dirs: vec![conversations.clone()],
        connection: ConnectionArgs {
            endpoint: String::new(),
            user: String::new(),
            password_file: None,
        },
        dry_run: false,
        dump: Some(dump.clone()),
        all: false,
        state_file: None,
    };

    assert!(import(&args, home.path()).is_err());
    assert_eq!(
        std::fs::read_to_string(dump.join("requests.ndjson")).unwrap(),
        "earlier\n"
    );
    let mut left: Vec<String> = std::fs::read_dir(&dump)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    left.sort();
    assert_eq!(left, ["requests.ndjson"]);

    // the same directory given twice is read once
    std::fs::remove_file(conversations.join("broken.db")).unwrap();
    let args = ImportArgs {
        dirs: vec![conversations.clone(), conversations.clone()],
        ..args
    };
    import(&args, home.path()).unwrap();
    let rows = ndjson(&std::fs::read(dump.join("requests.ndjson")).unwrap());
    assert_eq!(rows.len(), 3);
}

/// `antigravity usage --json` as agy 1.5.22 printed it, with the descriptions shortened
const USAGE_OUTPUT: &str = r#"{"conversation_id":"","status":"SUCCESS","response":"Gemini Models\tWeekly Limit Remaining\t95%\n","duration_seconds":0,"num_turns":0,"usage":{"input_tokens":0,"output_tokens":0,"thinking_tokens":0,"cache_read_tokens":0,"total_tokens":0},"command":{"name":"usage","data":{"description":"limits","groups":[{"name":"Gemini Models","buckets":[{"id":"gemini-weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":0.9482267498970032,"reset_time":"2026-12-08T06:03:50Z"},{"id":"gemini-5h","name":"Five Hour Limit Remaining","window":"5h","reset_time":"2026-12-01T21:57:39Z"}]},{"name":"Claude and GPT models","buckets":[{"id":"3p-weekly","name":"Weekly Limit Remaining","window":"weekly","remaining_fraction":1,"reset_time":"1970-01-01T00:00:00Z"}]}]}}}
"#;

#[test]
fn reads_usage_buckets_from_json_output() {
    let data = quota::usage_data(USAGE_OUTPUT).unwrap();
    let usage = quota::Usage::parse(&data).unwrap();
    let buckets: Vec<_> = usage
        .buckets()
        .map(|bucket| {
            (
                bucket.id.as_str(),
                bucket.remaining_fraction,
                bucket.reset_time.to_rfc3339(),
            )
        })
        .collect();
    assert_eq!(
        buckets,
        [
            (
                "gemini-weekly",
                0.9482267498970032,
                "2026-12-08T06:03:50+00:00".into()
            ),
            // a used-up bucket, with its fraction left out
            ("gemini-5h", 0.0, "2026-12-01T21:57:39+00:00".to_string()),
            ("3p-weekly", 1.0, "1970-01-01T00:00:00+00:00".into()),
        ]
    );
    // the stored body is the command's data, which chat.quota_windows reads
    assert_eq!(data["groups"][0]["buckets"][0]["id"], "gemini-weekly");
}

#[test]
fn a_failed_usage_run_is_an_error() {
    let output = r#"{"conversation_id":"","status":"ERROR","response":"","error":"authentication failed or timed out","num_turns":0}"#;
    let error = quota::usage_data(output).unwrap_err();
    assert!(format!("{error:#}").contains("authentication failed"));
    // without a login, agy prints its error to stderr and nothing to stdout
    assert!(quota::usage_data("").is_err());
}

#[test]
fn parses_tier_from_acp_session_new() {
    let reply: serde_json::Value = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 2,
        "result": {
            "sessionId": "236e5088-0cf4-4f20-a89b-98b129278f72",
            "_meta": {
                "antigravity": {
                    "tier": {
                        "id": "g1-ultra-tier",
                        "name": "Google AI Ultra",
                        "upgradeUri": ""
                    }
                }
            }
        }
    });
    let parsed = tier::parse_session_new(&reply).unwrap();
    assert_eq!(
        parsed.session_id.as_deref(),
        Some("236e5088-0cf4-4f20-a89b-98b129278f72")
    );
    assert_eq!(
        parsed.tier,
        tier::Tier {
            id: "g1-ultra-tier".into(),
            name: "Google AI Ultra".into(),
        }
    );
    assert_eq!(
        tier::account_prefix("gemini-58e88b33-a@example.com.json").unwrap(),
        "gemini-58e88b33"
    );
    assert!(tier::account_prefix("gemini").is_err());
}

#[test]
fn syncs_gemini_tier_to_clickhouse_only_when_plan_changes() {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let inserted = Arc::new(Mutex::new(Vec::<String>::new()));
    let latest_plan = Arc::new(Mutex::new("Ultra Lite".to_owned()));

    let inserted_srv = Arc::clone(&inserted);
    let latest_srv = Arc::clone(&latest_plan);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut request_line = String::new();
            if reader.read_line(&mut request_line).unwrap_or(0) == 0 {
                continue;
            }
            let mut length = 0usize;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                    break;
                }
                if let Some((name, value)) = line.split_once(':') {
                    if name.eq_ignore_ascii_case("content-length") {
                        length = value.trim().parse().unwrap();
                    }
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let text = String::from_utf8(body).unwrap();

            let reply = if request_line.contains("INSERT") {
                inserted_srv.lock().unwrap().push(text.clone());
                let row: serde_json::Value = serde_json::from_str(text.trim()).unwrap();
                *latest_srv.lock().unwrap() = row["plan"].as_str().unwrap().to_owned();
                String::new()
            } else if text.contains("chat.plan_tiers") {
                if request_line.contains("param_tier=g1-ultra-tier") {
                    "Ultra\t200\t10\n".to_owned()
                } else {
                    String::new()
                }
            } else if text.contains("chat.account_plans") {
                format!("{}\n", latest_srv.lock().unwrap())
            } else {
                String::new()
            };
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                reply.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(reply.as_bytes()).unwrap();
        }
    });

    let clickhouse =
        super::clickhouse::ClickHouse::new(&format!("http://{address}"), "chat", "x").unwrap();
    let ultra = tier::Tier {
        id: "g1-ultra-tier".into(),
        name: "Google AI Ultra".into(),
    };

    // first sync sees Ultra Lite -> Ultra and inserts one row
    let first = tier::sync_tier(
        "gemini-58e88b33-a@example.com.json",
        ultra.clone(),
        &clickhouse,
    )
    .unwrap();
    assert!(matches!(first, tier::SyncOutcome::Recorded { .. }));
    assert_eq!(inserted.lock().unwrap().len(), 1);
    let recorded: serde_json::Value =
        serde_json::from_str(inserted.lock().unwrap()[0].trim()).unwrap();
    assert_eq!(recorded["account"], "gemini-58e88b33");
    assert_eq!(recorded["plan"], "Ultra");
    assert_eq!(recorded["monthly_usd"], 200.0);
    assert_eq!(recorded["quota_weight"], 10.0);

    // second sync sees Ultra already current and writes nothing
    let second = tier::sync_tier("gemini-58e88b33-a@example.com.json", ultra, &clickhouse).unwrap();
    assert!(matches!(second, tier::SyncOutcome::Unchanged { .. }));
    assert_eq!(inserted.lock().unwrap().len(), 1);

    // an unknown tier fails loudly instead of writing a bogus row
    let unknown = tier::Tier {
        id: "g1-unknown-tier".into(),
        name: "Mystery".into(),
    };
    let err =
        tier::sync_tier("gemini-58e88b33-a@example.com.json", unknown, &clickhouse).unwrap_err();
    assert!(format!("{err:#}").contains("g1-unknown-tier"));
}
