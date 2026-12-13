//! Antigravity hooks, wired up in `antigravity/hooks.json` as
//! `cmd hook agy <event>`
//!
//! Each `PreToolUse` event reads the camelCase hook payload on stdin and prints
//! `{"decision":"allow"}` or `{"decision":"deny","reason":"..."}` on stdout.
//! Unknown input, a read error, or a panic always fails open with `allow` so a
//! hook bug never blocks the agent

use std::io::Read;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::claude::agent::{exceeds_anthropic_effort_cap, MAX_EFFORT_REASON};
use super::claude::bash::{
    has_joined_commit_subject, is_ci_wait, only_true, whole_number, COMMIT_SUBJECT_REASON,
};
use super::claude::recommend;
use super::claude::shell::{Command, Script};

/// `WaitMsBeforeAsync` values below this threshold exist to intentionally
/// background commands in Antigravity (its schema suggests 500ms for background
/// commands and 5000-10000ms for synchronous commands)
const MIN_SYNC_WAIT_MS: u64 = 5000;

/// The hook events `antigravity/hooks.json` sends here
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Event {
    PreToolUse,
}

/// What a check decided about a tool call
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Allow,
    /// Block the tool call and show the agent why
    Deny(String),
}

impl Decision {
    /// Combines independent checks on the same call so every violation is shown
    fn all(decisions: impl IntoIterator<Item = Decision>) -> Decision {
        let reasons = decisions
            .into_iter()
            .filter_map(|decision| match decision {
                Decision::Deny(reason) => Some(reason),
                Decision::Allow => None,
            })
            .collect::<Vec<_>>();

        if reasons.is_empty() {
            Decision::Allow
        } else {
            Decision::Deny(reasons.join("\n\n"))
        }
    }
}

/// The fields of Antigravity's `PreToolUse` hook payload these checks read
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HookInput {
    #[serde(default)]
    pub tool_call: Option<ToolCall>,
}

#[derive(Debug, Default, Deserialize)]
pub struct ToolCall {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub args: Value,
}

#[derive(Debug, Serialize)]
#[serde(tag = "decision", rename_all = "lowercase")]
enum HookOutput {
    Allow,
    Deny { reason: String },
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ManageTaskArgs {
    action: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct RunCommandArgs {
    command_line: Option<String>,
    #[serde(default, deserialize_with = "whole_number")]
    wait_ms_before_async: Option<u64>,
    #[serde(default, deserialize_with = "only_true")]
    is_daemon: bool,
    #[serde(default, deserialize_with = "whole_number")]
    notification_timeout_seconds: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct T3ToolCallArgs {
    name: Option<String>,
    #[serde(default)]
    arguments: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct CallMcpToolArgs {
    server_name: Option<String>,
    tool_name: Option<String>,
    #[serde(default)]
    arguments: Value,
}

const ALLOW_JSON: &str = r#"{"decision":"allow"}"#;

pub const SCHEDULE_REASON: &str = "Do not use Antigravity's built-in `schedule` tool; it holds timers inside Antigravity outside T3 and homebased. Use T3 `schedule_task` (via `mcp_t3-code_tool_call` or `acp-mcp-call schedule_task`) for recurring or timed prompts, `homebased message send --self --in <duration> -- <note>` for a one-shot reminder, or `homebased task run` and end the turn for builds, CI, or commands.";

pub const MANAGE_TASK_POLL_REASON: &str = "Do not poll Antigravity background tasks with `manage_task` (`status` / `list`). End the turn or stop an unwanted task with `manage_task` `Action: \"kill\"`; long commands belong in `homebased task run` (not Antigravity background tasks).";

pub fn daemon_reason() -> String {
    format!(
        "Do not start Antigravity daemon background tasks (`IsDaemon: true`). Start long-lived processes such as dev servers, proxies, or emulators with `{}` (or `--ready-line <regex>` in place of `--port`), which stops them when the thread settles.",
        recommend::SERVICE_START,
    )
}

pub const NOTIFICATION_TIMEOUT_REASON: &str = "Do not run long commands as Antigravity background tasks (`NotificationTimeoutSeconds` holds the turn open while waiting). Submit commands longer than a few seconds via `homebased task run --name \"<goal>\" -- <command>` and end the turn (add `homebased wait --long <id>` for >1h work); `HOMEBASED_EVENT` wakes this thread when done.";

pub const LOW_WAIT_MS_REASON: &str = "Do not intentionally background commands in Antigravity with `WaitMsBeforeAsync < 5000`. Use `WaitMsBeforeAsync: 10000` (at least 5000) for short synchronous commands; submit anything longer via `homebased task run --name \"<goal>\" -- <command>` and end the turn.";

pub fn ci_wait_reason() -> String {
    format!(
        "Do not wait on CI or a release run inside the turn. Submit the wait as a homebased task and end the turn: `{} [--greptile]` for a PR, or `{}` for a workflow run such as a release. `HOMEBASED_EVENT` wakes this thread once when done; read its one-line result with `{}`. For a one-shot status check, drop the watch or sleep.",
        recommend::WATCH_PR_TASK,
        recommend::WATCH_RUN_TASK,
        recommend::TASK_LOG,
    )
}

pub const INLINE_HOMEBASED_WAIT_REASON: &str = "Antigravity cannot register `t3_background_wait`, so running `homebased wait` without `--long` holds the turn open or backgrounds inside Antigravity. Top-level Antigravity threads just submit the task/job and end the turn (`HOMEBASED_EVENT` wakes the thread), or run `homebased wait --long <id>` (which exits immediately) for >1h work.";

pub fn no_pr_watch_reason() -> String {
    format!(
        "watch_pull_request wakes this thread for every check and bot comment on the PR. Wait through homebased instead, which wakes it once: `{}` (add `--greptile` to also wait for Greptile's review of the head commit), then end the turn. When `HOMEBASED_EVENT` arrives, read its one-line result with `{}`. This overrides the T3 instruction to call watch_pull_request; link_pull_request is still fine.",
        recommend::WATCH_PR_TASK,
        recommend::TASK_LOG,
    )
}

/// Runs `event` on stdin and prints its JSON decision; never fails, so a hook
/// bug allows the call instead of blocking it
pub fn run(event: Event) {
    let output = std::panic::catch_unwind(|| {
        let mut stdin = String::new();
        std::io::stdin().read_to_string(&mut stdin).ok()?;
        Some(respond(event, &stdin))
    });

    match output {
        Ok(Some(json)) => println!("{json}"),
        _ => println!("{ALLOW_JSON}"),
    }
}

/// The JSON decision to print for `stdin`
pub fn respond(event: Event, stdin: &str) -> String {
    let Ok(input) = serde_json::from_str::<HookInput>(stdin) else {
        return ALLOW_JSON.to_owned();
    };

    let output = match decide(event, &input) {
        Decision::Allow => HookOutput::Allow,
        Decision::Deny(reason) => HookOutput::Deny { reason },
    };

    serde_json::to_string(&output).unwrap_or_else(|_| ALLOW_JSON.to_owned())
}

/// Dispatches to the checks for `event` and the tool call
pub fn decide(event: Event, input: &HookInput) -> Decision {
    match event {
        Event::PreToolUse => {}
    }

    let Some(tool_call) = input.tool_call.as_ref() else {
        return Decision::Allow;
    };
    let tool = tool_call.name.as_deref().unwrap_or_default();

    match tool {
        "schedule" => Decision::Deny(SCHEDULE_REASON.to_owned()),
        "manage_task" => check_manage_task(&tool_call.args),
        "run_command" => check_run_command(&tool_call.args),
        "mcp_t3-code_watch_pull_request" => Decision::Deny(no_pr_watch_reason()),
        "mcp_t3-code_delegate_task" => check_delegate_task(&tool_call.args),
        "mcp_t3-code_tool_call" => check_t3_tool_call(&tool_call.args),
        "call_mcp_tool" => check_call_mcp_tool(&tool_call.args),
        _ => Decision::Allow,
    }
}

fn check_manage_task(args: &Value) -> Decision {
    let Ok(manage) = ManageTaskArgs::deserialize(args) else {
        return Decision::Allow;
    };

    let Some(action) = manage.action.as_deref() else {
        return Decision::Allow;
    };

    if action.eq_ignore_ascii_case("status") || action.eq_ignore_ascii_case("list") {
        Decision::Deny(MANAGE_TASK_POLL_REASON.to_owned())
    } else {
        Decision::Allow
    }
}

fn check_run_command(args: &Value) -> Decision {
    let Ok(run) = RunCommandArgs::deserialize(args) else {
        return Decision::Allow;
    };

    let mut decisions = Vec::new();

    if run.is_daemon {
        decisions.push(Decision::Deny(daemon_reason()));
    }

    if run
        .notification_timeout_seconds
        .is_some_and(|seconds| seconds > 0)
    {
        decisions.push(Decision::Deny(NOTIFICATION_TIMEOUT_REASON.to_owned()));
    }

    if run
        .wait_ms_before_async
        .is_some_and(|ms| (1..MIN_SYNC_WAIT_MS).contains(&ms))
    {
        decisions.push(Decision::Deny(LOW_WAIT_MS_REASON.to_owned()));
    }

    if let Some(command) = run.command_line.as_deref() {
        if is_ci_wait(command) {
            decisions.push(Decision::Deny(ci_wait_reason()));
        }

        if runs_inline_homebased_wait(command) {
            decisions.push(Decision::Deny(INLINE_HOMEBASED_WAIT_REASON.to_owned()));
        }

        if has_joined_commit_subject(command) {
            decisions.push(Decision::Deny(COMMIT_SUBJECT_REASON.to_owned()));
        }
    }

    Decision::all(decisions)
}

fn check_delegate_task(args: &Value) -> Decision {
    if exceeds_anthropic_effort_cap(args, false) {
        Decision::Deny(MAX_EFFORT_REASON.to_owned())
    } else {
        Decision::Allow
    }
}

fn check_t3_tool_call(args: &Value) -> Decision {
    let Ok(call) = T3ToolCallArgs::deserialize(args) else {
        return Decision::Allow;
    };

    let inner = decode_json_object(&call.arguments);
    match call.name.as_deref() {
        Some("watch_pull_request") => Decision::Deny(no_pr_watch_reason()),
        Some("delegate_task") => check_delegate_task(&inner),
        _ => Decision::Allow,
    }
}

fn check_call_mcp_tool(args: &Value) -> Decision {
    let Ok(call) = CallMcpToolArgs::deserialize(args) else {
        return Decision::Allow;
    };

    if call.server_name.as_deref() != Some("t3-code") {
        return Decision::Allow;
    }

    let inner = decode_json_object(&call.arguments);
    match call.tool_name.as_deref() {
        Some("watch_pull_request") => Decision::Deny(no_pr_watch_reason()),
        Some("delegate_task") => check_delegate_task(&inner),
        Some("tool_call") => check_t3_tool_call(&inner),
        _ => Decision::Allow,
    }
}

/// Some MCP layers encode `arguments` as a JSON string rather than an inline object
fn decode_json_object(value: &Value) -> Value {
    match value {
        Value::String(raw) => serde_json::from_str(raw).unwrap_or(Value::Null),
        other => other.clone(),
    }
}

/// Whether `command` runs `homebased wait` without `--long`, which blocks inline
/// instead of returning immediately
fn runs_inline_homebased_wait(command: &str) -> bool {
    if !command.contains("homebased") || !command.contains("wait") {
        return false;
    }

    Script::parse(command).runs(is_inline_homebased_wait)
}

fn is_inline_homebased_wait(command: &Command) -> bool {
    if command.program() != "homebased" {
        return false;
    }

    let mut args = command.args();
    let subcommand = loop {
        let Some(arg) = args.next() else {
            return false;
        };
        match arg {
            "-m" | "--machine" | "--socket" => {
                args.next();
            }
            arg if arg.starts_with('-') => {}
            subcommand => break subcommand,
        }
    };

    if subcommand != "wait" {
        return false;
    }

    !args.any(|arg| matches!(arg, "--long" | "-h" | "--help"))
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use serde_json::{json, Value};

    use super::{
        ci_wait_reason, daemon_reason, no_pr_watch_reason, respond, Decision, Event,
        INLINE_HOMEBASED_WAIT_REASON, LOW_WAIT_MS_REASON, MANAGE_TASK_POLL_REASON,
        NOTIFICATION_TIMEOUT_REASON, SCHEDULE_REASON,
    };
    use crate::cmd::hook::claude::agent::MAX_EFFORT_REASON;
    use crate::cmd::hook::claude::bash::COMMIT_SUBJECT_REASON;
    use crate::cmd::hook::claude::recommend;
    use crate::cmd::main_cmd::Cmd;

    fn pre(name: &str, args: Value) -> String {
        json!({
            "conversationId": "c1",
            "hookEventName": "PreToolUse",
            "stepIdx": 1,
            "toolCall": {
                "id": "toolu_1",
                "name": name,
                "args": args,
            }
        })
        .to_string()
    }

    fn decision(stdin: &str) -> Decision {
        let output = respond(Event::PreToolUse, stdin);
        let value: Value = serde_json::from_str(&output).unwrap();
        match value["decision"].as_str().unwrap() {
            "allow" => Decision::Allow,
            "deny" => Decision::Deny(value["reason"].as_str().unwrap().to_owned()),
            other => panic!("unexpected decision {other:?} in {output}"),
        }
    }

    #[test]
    fn unknown_and_malformed_inputs_allow() {
        let cases = [
            "",
            "not json",
            "[]",
            "{}",
            r#"{"toolCall": {"name": "run_command"}}"#,
            r#"{"toolCall": {"name": "run_command", "args": {"CommandLine": 5}}}"#,
            r#"{"toolCall": {"name": "read_file", "args": {"Path": "/x"}}}"#,
            r#"{"toolCall": {"name": "invoke_subagent", "args": {"TypeName": "research"}}}"#,
        ];

        for stdin in cases {
            assert_eq!(decision(stdin), Decision::Allow, "{stdin}");
        }
    }

    #[test]
    fn schedule_is_always_denied() {
        let stdin = pre(
            "schedule",
            json!({"DurationSeconds": 60, "Prompt": "check"}),
        );
        assert_eq!(decision(&stdin), Decision::Deny(SCHEDULE_REASON.to_owned()));
    }

    #[test]
    fn manage_task_denies_polling_and_allows_kill() {
        for action in ["status", "STATUS", "list", "List"] {
            let stdin = pre("manage_task", json!({"Action": action, "TaskId": "t1"}));
            assert_eq!(
                decision(&stdin),
                Decision::Deny(MANAGE_TASK_POLL_REASON.to_owned()),
                "{action}"
            );
        }

        for action in ["kill", "send_input"] {
            let stdin = pre("manage_task", json!({"Action": action, "TaskId": "t1"}));
            assert_eq!(decision(&stdin), Decision::Allow, "{action}");
        }
    }

    #[test]
    fn run_command_inline_waiting_guards() {
        assert_eq!(
            decision(&pre(
                "run_command",
                json!({"CommandLine": "cargo test", "WaitMsBeforeAsync": 10000}),
            )),
            Decision::Allow
        );

        assert_eq!(
            decision(&pre(
                "run_command",
                json!({"CommandLine": "pnpm dev", "WaitMsBeforeAsync": 5000, "IsDaemon": true}),
            )),
            Decision::Deny(daemon_reason())
        );

        assert_eq!(
            decision(&pre(
                "run_command",
                json!({
                    "CommandLine": "bash run.sh",
                    "WaitMsBeforeAsync": 5000,
                    "NotificationTimeoutSeconds": 1200,
                }),
            )),
            Decision::Deny(NOTIFICATION_TIMEOUT_REASON.to_owned())
        );

        // proto3 zero default should not trigger a false deny
        assert_eq!(
            decision(&pre(
                "run_command",
                json!({
                    "CommandLine": "ls",
                    "WaitMsBeforeAsync": 5000,
                    "NotificationTimeoutSeconds": 0,
                }),
            )),
            Decision::Allow
        );

        assert_eq!(
            decision(&pre(
                "run_command",
                json!({"CommandLine": "cargo build", "WaitMsBeforeAsync": 500}),
            )),
            Decision::Deny(LOW_WAIT_MS_REASON.to_owned())
        );

        assert_eq!(
            decision(&pre(
                "run_command",
                json!({"CommandLine": "gh run watch 123", "WaitMsBeforeAsync": 5000}),
            )),
            Decision::Deny(ci_wait_reason())
        );

        assert_eq!(
            decision(&pre(
                "run_command",
                json!({"CommandLine": "git commit -m 'subject\nbody'", "WaitMsBeforeAsync": 5000}),
            )),
            Decision::Deny(COMMIT_SUBJECT_REASON.to_owned())
        );
    }

    #[test]
    fn homebased_wait_allows_long_and_denies_blocking_waits() {
        let denied = [
            "homebased wait --next abc",
            "homebased --json wait --next --final-only abc def",
            "homebased wait abc",
            "homebased --machine worker-host wait --next abc",
            "bash -c 'homebased wait --next abc'",
        ];
        for command in denied {
            let stdin = pre(
                "run_command",
                json!({"CommandLine": command, "WaitMsBeforeAsync": 10000}),
            );
            assert_eq!(
                decision(&stdin),
                Decision::Deny(INLINE_HOMEBASED_WAIT_REASON.to_owned()),
                "{command}"
            );
        }

        let allowed = [
            "homebased wait --long abc",
            "homebased --json wait --long abc def",
            "homebased wait --help",
            "homebased task run --name \"wait\" -- cargo test",
            "echo \"homebased wait --next abc\"",
        ];
        for command in allowed {
            let stdin = pre(
                "run_command",
                json!({"CommandLine": command, "WaitMsBeforeAsync": 10000}),
            );
            assert_eq!(decision(&stdin), Decision::Allow, "{command}");
        }
    }

    #[test]
    fn t3_watch_pull_request_is_denied_across_mcp_forms() {
        let want = Decision::Deny(no_pr_watch_reason());

        assert_eq!(
            decision(&pre(
                "mcp_t3-code_watch_pull_request",
                json!({"url": "https://github.com/o/r/pull/1"}),
            )),
            want
        );
        assert_eq!(
            decision(&pre(
                "mcp_t3-code_tool_call",
                json!({"name": "watch_pull_request", "arguments": {"url": "https://github.com/o/r/pull/1"}}),
            )),
            want
        );
        assert_eq!(
            decision(&pre(
                "call_mcp_tool",
                json!({"ServerName": "t3-code", "ToolName": "watch_pull_request", "Arguments": {}}),
            )),
            want
        );
        assert_eq!(
            decision(&pre(
                "call_mcp_tool",
                json!({
                    "ServerName": "t3-code",
                    "ToolName": "tool_call",
                    "Arguments": {"name": "watch_pull_request", "arguments": {}},
                }),
            )),
            want
        );
        assert_eq!(
            decision(&pre(
                "mcp_t3-code_tool_call",
                json!({"name": "link_pull_request", "arguments": {"url": "https://github.com/o/r/pull/1"}}),
            )),
            Decision::Allow
        );
    }

    #[test]
    fn delegate_task_caps_anthropic_max_effort_but_allows_non_claude_default() {
        let want = Decision::Deny(MAX_EFFORT_REASON.to_owned());

        assert_eq!(
            decision(&pre(
                "mcp_t3-code_delegate_task",
                json!({
                    "task": "audit",
                    "target": {
                        "providerInstanceId": "claude",
                        "model": "claude-opus-5-5",
                        "options": {"effort": "max"}
                    }
                }),
            )),
            want
        );

        // in Antigravity, an omitted provider/model inherits Gemini, not Claude
        assert_eq!(
            decision(&pre(
                "mcp_t3-code_delegate_task",
                json!({
                    "task": "audit",
                    "target": {
                        "options": {"effort": "max"}
                    }
                }),
            )),
            Decision::Allow
        );

        assert_eq!(
            decision(&pre(
                "mcp_t3-code_delegate_task",
                json!({
                    "task": "audit",
                    "target": {
                        "providerInstanceId": "claude",
                        "model": "claude-opus-5-5",
                        "options": {"effort": "high"}
                    }
                }),
            )),
            Decision::Allow
        );
    }

    #[test]
    fn multiple_run_command_denies_show_all_reasons() {
        let stdin = pre(
            "run_command",
            json!({
                "CommandLine": "gh run watch 1",
                "WaitMsBeforeAsync": 500,
                "NotificationTimeoutSeconds": 600,
            }),
        );
        let Decision::Deny(reason) = decision(&stdin) else {
            panic!("expected deny");
        };
        assert!(reason.contains(NOTIFICATION_TIMEOUT_REASON), "{reason}");
        assert!(reason.contains(LOW_WAIT_MS_REASON), "{reason}");
        assert!(reason.contains("Do not wait on CI"), "{reason}");
    }

    #[test]
    fn recommended_commands_pass_and_parse() {
        let fill = |command: &str| {
            command
                .replace("<n>", "5")
                .replace("<workflow>", "release-cmd")
                .replace("<sha>", "HEAD")
                .replace("<id>", "a")
                .replace("<name>", "api")
                .replace("<port>", "8787")
                .replace("<command>", "cargo test")
                .replace("<goal>", "build")
                .replace("<duration>", "10m")
                .replace("<note>", "check")
        };

        for task in [
            recommend::WATCH_PR_TASK.to_owned(),
            format!("{} --greptile", recommend::WATCH_PR_TASK),
            recommend::WATCH_RUN_TASK.to_owned(),
        ] {
            let command = fill(&task);
            let stdin = pre(
                "run_command",
                json!({"CommandLine": command, "WaitMsBeforeAsync": 10000}),
            );
            assert_eq!(decision(&stdin), Decision::Allow, "{command}");

            let (_, cmd) = command.split_once(" -- ").unwrap();
            let words = cmd.split_whitespace().collect::<Vec<_>>();
            assert_eq!(words[0], "cmd");
            Cmd::try_parse_from(&words).unwrap_or_else(|error| panic!("{cmd}: {error}"));
        }

        for command in [
            fill(recommend::SERVICE_START),
            fill(recommend::TASK_LOG),
            fill("homebased wait --long <id>"),
            fill("homebased task run --name \"<goal>\" -- <command>"),
            fill("homebased message send --self --in <duration> -- <note>"),
        ] {
            let stdin = pre(
                "run_command",
                json!({"CommandLine": command, "WaitMsBeforeAsync": 10000}),
            );
            assert_eq!(decision(&stdin), Decision::Allow, "{command}");
        }
    }
}
