use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::Value;

// Antigravity expects a JSON object with a required `decision` field on stdout
// and exit 0, so every input must exit 0 and print one valid JSON object
fn hook(event: &str, stdin: &str) -> Output {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_cmd"))
        .args(["hook", "agy", event])
        .env("HOME", home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn hook_prints_allow_or_deny_json() {
    let deny_schedule = r#"{"toolCall": {"name": "schedule", "args": {"DurationSeconds": 60}}}"#;
    let deny_poll = r#"{"toolCall": {"name": "manage_task", "args": {"Action": "status"}}}"#;
    let deny_timeout = r#"{"toolCall": {"name": "run_command", "args": {"CommandLine": "cargo test", "WaitMsBeforeAsync": 5000, "NotificationTimeoutSeconds": 600}}}"#;
    let deny_ci = r#"{"toolCall": {"name": "run_command", "args": {"CommandLine": "gh run watch 1", "WaitMsBeforeAsync": 10000}}}"#;
    let deny_wait = r#"{"toolCall": {"name": "run_command", "args": {"CommandLine": "homebased wait --next a", "WaitMsBeforeAsync": 10000}}}"#;
    let deny_pr_watch = r#"{"toolCall": {"name": "mcp_t3-code_tool_call", "args": {"name": "watch_pull_request", "arguments": {}}}}"#;
    let allowed_cmd = r#"{"toolCall": {"name": "run_command", "args": {"CommandLine": "cargo test", "WaitMsBeforeAsync": 10000}}}"#;
    let allowed_long = r#"{"toolCall": {"name": "run_command", "args": {"CommandLine": "homebased wait --long a", "WaitMsBeforeAsync": 10000}}}"#;
    let allowed_kill =
        r#"{"toolCall": {"name": "manage_task", "args": {"Action": "kill", "TaskId": "t1"}}}"#;

    let cases = [
        (
            deny_schedule,
            Some("Do not use Antigravity's built-in `schedule`"),
        ),
        (deny_poll, Some("Do not poll Antigravity background tasks")),
        (
            deny_timeout,
            Some("Do not run long commands as Antigravity background tasks"),
        ),
        (deny_ci, Some("Do not wait on CI")),
        (
            deny_wait,
            Some("Antigravity cannot register `t3_background_wait`"),
        ),
        (deny_pr_watch, Some("watch_pull_request wakes this thread")),
        (allowed_cmd, None),
        (allowed_long, None),
        (allowed_kill, None),
        ("not json", None),
        ("", None),
    ];

    for (stdin, deny) in cases {
        let output = hook("pre-tool-use", stdin);
        assert!(output.status.success(), "{stdin}: {output:?}");

        let stdout = String::from_utf8(output.stdout).unwrap();
        let json: Value = serde_json::from_str(&stdout).unwrap();
        match deny {
            None => assert_eq!(json["decision"], "allow", "{stdin}: {stdout}"),
            Some(prefix) => {
                assert_eq!(json["decision"], "deny", "{stdin}: {stdout}");
                let reason = json["reason"].as_str().unwrap();
                assert!(reason.starts_with(prefix), "{reason}");
            }
        }
    }
}

#[test]
fn answers_from_a_deleted_directory() {
    let home = tempfile::tempdir().unwrap();
    let gone = home.path().join("gone");
    let deny_schedule = r#"{"toolCall": {"name": "schedule", "args": {"DurationSeconds": 60}}}"#;

    let mut child = Command::new("sh")
        .args([
            "-c",
            r#"mkdir "$1" && cd "$1" && rmdir "$1" && exec "$2" hook agy pre-tool-use"#,
            "sh",
        ])
        .arg(&gone)
        .arg(env!("CARGO_BIN_EXE_cmd"))
        .env("HOME", home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(deny_schedule.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"deny\""), "{stdout}");
}
