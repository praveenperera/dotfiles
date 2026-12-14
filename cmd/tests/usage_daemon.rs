//! Run the CLI as separate clients and daemon restarts against fixed Lookout readings

use chrono::Utc;
use serde_json::{json, Value};
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};
use wiremock::{matchers::path, Mock, MockServer, ResponseTemplate};

async fn source(server: &MockServer, remaining: f64, reset: i64, age: i64) {
    server.reset().await;
    let now = Utc::now().timestamp();
    let weekly = if age > 1800 {
        json!({"status":"stale","observed_at":now-age})
    } else {
        json!({"status":"live","observed_at":now-age,"reset_at":reset,"used":100.-remaining,"pace":50.-remaining})
    };
    let data = json!({"at":now,"accounts":[{"id":"codex-abcd","provider":"codex","weekly":weekly,"weight":1.0}],"errors":{},"providers":{}});
    Mock::given(path("/usage/pace.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(data))
        .mount(server)
        .await;
}

fn invoke(dir: &Path, server: &MockServer, args: &[&str]) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_cmd"))
        .current_dir(dir)
        .env("XDG_STATE_HOME", dir)
        .env("CMD_USAGE_URL", server.uri())
        .env(
            "PATH",
            format!(
                "{}:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin",
                dir.display()
            ),
        )
        .env_remove("HOMEBASED_TASK_ID")
        .env(
            "T3CODE_THREAD_ID",
            if args[0] == "subscribe" {
                "example"
            } else {
                "daemon"
            },
        )
        .env(
            "CLAUDE_CODE_SESSION_ID",
            if args[0] == "subscribe" {
                ""
            } else {
                "daemon-only"
            },
        )
        .args(["usage", "--json"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    if output.stdout.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

fn executable(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\nset -eu\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retry_reuses_the_event_and_a_repeat_waits_for_clear() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let server = MockServer::start().await;
    let run = |args: &[&str]| invoke(dir, &server, args);
    let reset = Utc::now().timestamp() + 302400;
    source(&server, 60., reset, 0).await;
    executable(dir, "check", "cat > failed; exit 1");
    let id = run(&[
        "subscribe",
        "--account",
        "codex-abcd",
        "--jq",
        ".current.weekly.pace < -5",
        "--callback",
        "./check",
        "--repeat",
    ]);
    let key = id["id"].as_str().unwrap();
    run(&["daemon", "--once"]);
    let failed = fs::read(dir.join("failed")).unwrap();
    assert!(run(&["subscriptions"])[key]["error"]
        .as_str()
        .unwrap()
        .contains("exit"));
    executable(dir, "check", "cat >> delivered");
    run(&["daemon", "--once"]);
    run(&["daemon", "--once"]);
    assert_eq!(fs::read(dir.join("delivered")).unwrap(), failed);
    let event: Value = serde_json::from_slice(&failed).unwrap();
    assert_eq!(event["current"]["accounts"][0]["weekly"]["used"], 40.0);
    assert_eq!(event["subscription"], key);
    source(&server, 40., reset, 0).await;
    run(&["daemon", "--once"]);
    source(&server, 60., reset, 0).await;
    run(&["daemon", "--once"]);
    assert!(fs::read(dir.join("delivered")).unwrap().len() > failed.len());
    assert_eq!(run(&["unsubscribe", key])["removed"], key);
    assert_eq!(run(&["subscriptions"]), json!({}));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn crossing_ignores_gaps_and_resets_and_schedules_one_self_message() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let server = MockServer::start().await;
    let run = |args: &[&str]| invoke(dir, &server, args);
    executable(
        dir,
        "homebased",
        r#"test -z "${CLAUDE_CODE_SESSION_ID:-}" && echo "$T3CODE_THREAD_ID $*" >> sent"#,
    );
    let reset = Utc::now().timestamp() + 302400;
    let id = run(&[
        "subscribe",
        "--account",
        "codex-abcd",
        "--jq",
        ".previous.weekly.pace > 0 and .current.weekly.pace <= 0",
        "--notify-self",
        "--message",
        "Resume work",
    ]);
    for (left, end, age) in [
        (60., reset, 0),
        (40., reset, 0),
        (60., reset, 1900),
        (60., reset, 0),
        (40., reset, 0),
        (60., reset + 7200, 0),
        (40., reset + 7200, 0),
    ] {
        source(&server, left, end, age).await;
        run(&["daemon", "--once"]);
        assert!(!dir.join("sent").exists());
    }
    assert!(run(&["subscriptions"])[id["id"].as_str().unwrap()].is_object());
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    source(&server, 60., reset + 7200, 0).await;
    run(&["daemon", "--once"]);
    run(&["daemon", "--once"]);
    let sent = fs::read_to_string(dir.join("sent")).unwrap();
    assert_eq!(sent.lines().count(), 1);
    assert!(sent.starts_with("example message send --self --at "));
    assert!(sent.contains("--message-id") && sent.contains("Resume work"));
    assert_eq!(run(&["subscriptions"]), json!({}));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn invalid_filters_cannot_wake_the_agent_or_block_other_alerts() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let server = MockServer::start().await;
    let run = |args: &[&str]| invoke(dir, &server, args);
    executable(dir, "homebased", "echo \"$*\" >> sent");
    let reset = Utc::now().timestamp() + 302400;
    source(&server, 60., reset, 0).await;
    for filter in [
        "empty",
        "true,false",
        ".current.weekly.pace",
        "error(\"oops\")",
    ] {
        run(&[
            "subscribe",
            "--account",
            "codex-abcd",
            "--jq",
            filter,
            "--notify-self",
        ]);
    }
    run(&["subscribe","--provider","codex","--jq",
        ".current.accounts | length == 1 and all(.[]; .weekly.status == \"live\" and .weekly.pace < -5)",
        "--notify-self","--message","Team alert"]);
    run(&["daemon", "--once"]);
    let sent = fs::read_to_string(dir.join("sent")).unwrap();
    assert_eq!(sent.lines().count(), 1);
    assert!(sent.contains("Team alert"));
    let subs = run(&["subscriptions"]);
    let remaining = subs.as_object().unwrap();
    assert_eq!(remaining.len(), 4);
    assert!(remaining
        .values()
        .all(|sub| sub["error"].as_str().unwrap().contains("jq")));
}

#[test]
fn reject_invalid_jq_before_registration() {
    let temp = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_cmd"))
        .env("XDG_STATE_HOME", temp.path())
        .args([
            "usage",
            "subscribe",
            "--jq",
            ".current <",
            "--callback",
            "/bin/sh",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("syntax error"));
    assert!(!temp.path().join("cmd/usage/subscriptions.json").exists());
}
