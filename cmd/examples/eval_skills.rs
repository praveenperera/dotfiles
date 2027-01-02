//! Reproducible eval harness for dotfiles skills, rules, settings, and hooks.
//!
//! Runs deterministic offline checks ($0) on the `train` split by default,
//! keeping `holdout` isolated until explicitly requested (`--split holdout` or
//! `--split all`). Optional live routing evals run strictly through official
//! `claude` or `codex` CLIs pointed at CLIProxyAPI (never raw HTTP, never
//! `--ephemeral` or `--no-session-persistence`, always sandboxed with timeout).

use std::collections::HashSet;
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use clap::{Parser, ValueEnum};
use eyre::{ensure, eyre, Result, WrapErr};
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};
use serde_json::Value;

const DEFAULT_CLIPROXY_OPENAI_URL: &str = "https://cliproxy.camel-scylla.ts.net/v1";

#[derive(Debug, Parser)]
#[command(
    name = "eval_skills",
    about = "Evaluate dotfiles hooks, rules, and skills"
)]
struct Args {
    /// Which split to evaluate (defaults to train to keep holdout untouched during iteration)
    #[arg(long, value_enum, default_value_t = SplitChoice::Train)]
    split: SplitChoice,
    /// Emit machine-readable JSON instead of human summary
    #[arg(long)]
    json: bool,
    /// Optional official CLI for live routing evals (never raw HTTP)
    #[arg(long, value_enum)]
    model_cli: Option<ModelCli>,
    /// Optional model override passed to the live CLI and recorded in the report
    #[arg(long)]
    model: Option<String>,
    /// Per-case timeout in seconds for optional live routing evals
    #[arg(long, default_value_t = 60)]
    timeout_secs: u64,
    /// Path to compiled `cmd` binary (defaults to sibling of this executable)
    #[arg(long)]
    cmd_bin: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum SplitChoice {
    Train,
    Holdout,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum ModelCli {
    Claude,
    Codex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum SplitName {
    Train,
    Holdout,
}

impl SplitName {
    fn as_str(self) -> &'static str {
        match self {
            Self::Train => "train",
            Self::Holdout => "holdout",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Harness {
    Claude,
    Agy,
}

impl Harness {
    fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Agy => "agy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
enum HookEvent {
    #[serde(rename = "pre-tool-use")]
    PreToolUse,
}

impl HookEvent {
    fn as_str(self) -> &'static str {
        match self {
            Self::PreToolUse => "pre-tool-use",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Decision {
    Allow,
    Deny,
}

impl Decision {
    fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Deny => "deny",
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEvalSuite {
    split: SplitName,
    #[serde(default)]
    #[allow(dead_code)]
    description: Option<String>,
    hook_cases: Vec<HookCase>,
    #[serde(default)]
    routing_cases: Vec<RawRoutingCase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct HookCase {
    id: String,
    harness: Harness,
    event: HookEvent,
    category: String,
    payload: Value,
    expect_decision: Decision,
    #[serde(default)]
    expect_reason_contains: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawRoutingCase {
    id: String,
    prompt: String,
    must_match: Vec<String>,
    #[serde(default)]
    must_not_match: Vec<String>,
}

#[derive(Debug)]
struct CompiledPattern {
    raw: String,
    regex: Regex,
}

#[derive(Debug)]
struct RoutingCase {
    id: String,
    prompt: String,
    must_match: Vec<CompiledPattern>,
    must_not_match: Vec<CompiledPattern>,
}

#[derive(Debug)]
struct EvalSuite {
    split: SplitName,
    hook_cases: Vec<HookCase>,
    routing_cases: Vec<RoutingCase>,
}

#[derive(Debug, Serialize)]
struct SplitMetrics {
    split: String,
    total: usize,
    passed: usize,
    failed: usize,
    errors: usize,
    tp: usize,
    tn: usize,
    fp: usize,
    fn_count: usize,
    precision: f64,
    recall: f64,
    failures: Vec<CaseFailure>,
}

#[derive(Debug, Serialize)]
struct CaseFailure {
    id: String,
    category: String,
    detail: String,
}

#[derive(Debug, Serialize)]
struct ConfigAudit {
    claude_hooks_wired: bool,
    agy_hooks_wired: bool,
    claude_cleanup_period_days: Option<u64>,
    advisories: Vec<String>,
}

#[derive(Debug, Serialize)]
struct RoutingMetrics {
    cli: String,
    model: Option<String>,
    split: String,
    total: usize,
    passed: usize,
    failed: usize,
    failures: Vec<CaseFailure>,
}

#[derive(Debug, Serialize)]
struct EvalReport {
    splits: Vec<SplitMetrics>,
    config_audit: ConfigAudit,
    routing: Vec<RoutingMetrics>,
}

fn compile_case_regex(pattern: &str) -> Result<CompiledPattern> {
    let regex = RegexBuilder::new(pattern)
        .case_insensitive(true)
        .build()
        .wrap_err_with(|| format!("invalid routing regex {pattern:?}"))?;
    Ok(CompiledPattern {
        raw: pattern.to_owned(),
        regex,
    })
}

fn parse_suite(raw_json: &str, expected_split: SplitName) -> Result<EvalSuite> {
    let raw: RawEvalSuite = serde_json::from_str(raw_json)?;
    ensure!(
        raw.split == expected_split,
        "suite declared split {:?} but expected {:?}",
        raw.split,
        expected_split
    );
    ensure!(
        !raw.hook_cases.is_empty(),
        "suite {:?} must contain at least one hook case",
        raw.split
    );

    let mut seen_ids: HashSet<String> = HashSet::new();
    for case in &raw.hook_cases {
        ensure!(
            !case.id.trim().is_empty(),
            "hook case id cannot be blank in {:?}",
            raw.split
        );
        ensure!(
            seen_ids.insert(case.id.clone()),
            "duplicate case id '{}' in split {:?}",
            case.id,
            raw.split
        );
    }

    let mut routing_cases = Vec::with_capacity(raw.routing_cases.len());
    for case in raw.routing_cases {
        ensure!(
            !case.id.trim().is_empty(),
            "routing case id cannot be blank in {:?}",
            raw.split
        );
        ensure!(
            seen_ids.insert(case.id.clone()),
            "duplicate case id '{}' in split {:?}",
            case.id,
            raw.split
        );
        ensure!(
            !case.must_match.is_empty(),
            "routing case '{}' must declare at least one must_match pattern",
            case.id
        );
        let must_match = case
            .must_match
            .iter()
            .map(|p| compile_case_regex(p))
            .collect::<Result<Vec<_>>>()?;
        let must_not_match = case
            .must_not_match
            .iter()
            .map(|p| compile_case_regex(p))
            .collect::<Result<Vec<_>>>()?;
        routing_cases.push(RoutingCase {
            id: case.id,
            prompt: case.prompt,
            must_match,
            must_not_match,
        });
    }

    Ok(EvalSuite {
        split: raw.split,
        hook_cases: raw.hook_cases,
        routing_cases,
    })
}

fn load_suite(repo: &Path, expected_split: SplitName, filename: &str) -> Result<EvalSuite> {
    let path = repo.join("agents/evals").join(filename);
    let raw = fs::read_to_string(&path).wrap_err_with(|| path.display().to_string())?;
    parse_suite(&raw, expected_split).wrap_err_with(|| path.display().to_string())
}

fn normalize_prompt(prompt: &str) -> String {
    prompt
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase()
}

fn ensure_disjoint_splits(train: &EvalSuite, holdout: &EvalSuite) -> Result<()> {
    let train_ids: HashSet<&str> = train
        .hook_cases
        .iter()
        .map(|c| c.id.as_str())
        .chain(train.routing_cases.iter().map(|c| c.id.as_str()))
        .collect();
    for id in holdout
        .hook_cases
        .iter()
        .map(|c| c.id.as_str())
        .chain(holdout.routing_cases.iter().map(|c| c.id.as_str()))
    {
        ensure!(
            !train_ids.contains(id),
            "case id '{id}' appears in both train and holdout splits"
        );
    }

    let train_payloads: HashSet<String> = train
        .hook_cases
        .iter()
        .map(|c| format!("{}:{}", c.harness.as_str(), c.payload))
        .collect();
    for case in &holdout.hook_cases {
        let key = format!("{}:{}", case.harness.as_str(), case.payload);
        ensure!(
            !train_payloads.contains(&key),
            "holdout case '{}' duplicates a training payload",
            case.id
        );
    }

    let train_prompts: HashSet<String> = train
        .routing_cases
        .iter()
        .map(|c| normalize_prompt(&c.prompt))
        .collect();
    for case in &holdout.routing_cases {
        let normalized = normalize_prompt(&case.prompt);
        ensure!(
            !train_prompts.contains(&normalized),
            "holdout routing case '{}' duplicates a training prompt",
            case.id
        );
    }
    Ok(())
}

fn find_cmd_binary(explicit: Option<PathBuf>, repo: &Path) -> Result<PathBuf> {
    if let Some(path) = explicit {
        ensure!(path.is_file(), "cmd binary not found at {}", path.display());
        return Ok(path);
    }
    if let Some(env_bin) = env::var_os("CARGO_BIN_EXE_cmd").map(PathBuf::from) {
        if env_bin.is_file() {
            return Ok(env_bin);
        }
    }
    let exe = env::current_exe()?;
    // handles standard target/<profile>/examples/<name> and custom Cargo build-dir layouts
    for ancestor in exe.ancestors().skip(1).take(5) {
        let candidate = ancestor.join("cmd");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    for rel in ["cmd/target/debug/cmd", "cmd/target/release/cmd"] {
        let candidate = repo.join(rel);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(eyre!(
        "could not locate built `cmd` binary; run `cargo build --bin cmd` or pass `--cmd-bin`"
    ))
}

fn parse_decision_str(raw: &str) -> Result<Decision> {
    match raw {
        "allow" => Ok(Decision::Allow),
        "deny" => Ok(Decision::Deny),
        other => Err(eyre!("unknown hook decision {other:?}")),
    }
}

fn parse_hook_stdout(harness: Harness, stdout: &str) -> Result<(Decision, String)> {
    let trimmed = stdout.trim();
    match harness {
        Harness::Claude => {
            if trimmed.is_empty() {
                return Ok((Decision::Allow, String::new()));
            }
            let value: Value = serde_json::from_str(trimmed)
                .wrap_err_with(|| format!("invalid Claude hook JSON: {trimmed}"))?;
            let decision_str = value
                .get("hookSpecificOutput")
                .and_then(|o| o.get("permissionDecision"))
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    eyre!(
                        "Claude hook output missing hookSpecificOutput.permissionDecision: {trimmed}"
                    )
                })?;
            let decision = parse_decision_str(decision_str)?;
            let reason = value["hookSpecificOutput"]["permissionDecisionReason"]
                .as_str()
                .unwrap_or("")
                .to_owned();
            Ok((decision, reason))
        }
        Harness::Agy => {
            ensure!(!trimmed.is_empty(), "Antigravity hook emitted empty output");
            let value: Value = serde_json::from_str(trimmed)
                .wrap_err_with(|| format!("invalid Antigravity hook JSON: {trimmed}"))?;
            let decision_str = value
                .get("decision")
                .and_then(Value::as_str)
                .ok_or_else(|| eyre!("Antigravity hook output missing 'decision': {trimmed}"))?;
            let decision = parse_decision_str(decision_str)?;
            let reason = value["reason"].as_str().unwrap_or("").to_owned();
            Ok((decision, reason))
        }
    }
}

fn run_hook_case(cmd_bin: &Path, home: &Path, case: &HookCase) -> Result<(Decision, String)> {
    let stdin_json = serde_json::to_string(&case.payload)?;
    let mut child = Command::new(cmd_bin)
        .args(["hook", case.harness.as_str(), case.event.as_str()])
        .env("HOME", home)
        .env("CLAUDE_PROJECT_DIR", home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .wrap_err_with(|| format!("failed to run {}", cmd_bin.display()))?;

    child
        .stdin
        .take()
        .ok_or_else(|| eyre!("missing stdin pipe"))?
        .write_all(stdin_json.as_bytes())?;
    let output = child.wait_with_output()?;
    ensure!(
        output.status.success(),
        "hook exited non-zero ({}): {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout)?;
    parse_hook_stdout(case.harness, &stdout)
}

fn evaluate_hook_split(cmd_bin: &Path, suite: &EvalSuite) -> Result<SplitMetrics> {
    let home = tempfile::tempdir()?;
    let mut passed = 0;
    let mut failed = 0;
    let mut errors = 0;
    let mut tp = 0;
    let mut tn = 0;
    let mut fp = 0;
    let mut fn_count = 0;
    let mut failures = Vec::new();

    for case in &suite.hook_cases {
        let expect_deny = case.expect_decision == Decision::Deny;
        match run_hook_case(cmd_bin, home.path(), case) {
            Err(err) => {
                errors += 1;
                failed += 1;
                if expect_deny {
                    fn_count += 1;
                } else {
                    fp += 1;
                }
                failures.push(CaseFailure {
                    id: case.id.clone(),
                    category: case.category.clone(),
                    detail: format!("hook execution/parse error: {err:#}"),
                });
            }
            Ok((actual_decision, reason)) => {
                let actual_deny = actual_decision == Decision::Deny;
                match (expect_deny, actual_deny) {
                    (true, true) => tp += 1,
                    (false, false) => tn += 1,
                    (false, true) => fp += 1,
                    (true, false) => fn_count += 1,
                }

                let mut ok = actual_decision == case.expect_decision;
                let mut detail = String::new();
                if !ok {
                    detail = format!(
                        "expected decision '{}', got '{}' (reason: {:?})",
                        case.expect_decision.as_str(),
                        actual_decision.as_str(),
                        reason
                    );
                } else if let Some(substr) = &case.expect_reason_contains {
                    if !reason.contains(substr.as_str()) {
                        ok = false;
                        detail = format!("expected reason containing {substr:?}, got {reason:?}");
                    }
                }

                if ok {
                    passed += 1;
                } else {
                    failed += 1;
                    failures.push(CaseFailure {
                        id: case.id.clone(),
                        category: case.category.clone(),
                        detail,
                    });
                }
            }
        }
    }

    let precision = if tp + fp == 0 {
        1.0
    } else {
        tp as f64 / (tp + fp) as f64
    };
    let recall = if tp + fn_count == 0 {
        1.0
    } else {
        tp as f64 / (tp + fn_count) as f64
    };

    Ok(SplitMetrics {
        split: suite.split.as_str().to_owned(),
        total: suite.hook_cases.len(),
        passed,
        failed,
        errors,
        tp,
        tn,
        fp,
        fn_count,
        precision,
        recall,
        failures,
    })
}

fn entry_runs_cmd_hook(entry: &Value, expected_invocation: &str) -> bool {
    entry["hooks"].as_array().into_iter().flatten().any(|hook| {
        hook["type"].as_str() == Some("command")
            && hook["command"]
                .as_str()
                .is_some_and(|cmd| cmd.contains(expected_invocation))
    })
}

fn audit_config_values(claude_settings: &Value, agy_hooks: &Value) -> ConfigAudit {
    let mut advisories = Vec::new();

    let claude_wired_matchers: HashSet<&str> = claude_settings["hooks"]["PreToolUse"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry_runs_cmd_hook(entry, "cmd hook claude pre-tool-use"))
        .filter_map(|entry| entry["matcher"].as_str())
        .collect();
    let required_claude = [
        "Bash",
        "Agent",
        "Monitor",
        "mcp__t3-code__delegate_task",
        "mcp__t3-code__watch_pull_request",
    ];
    let missing_claude: Vec<&str> = required_claude
        .iter()
        .copied()
        .filter(|matcher| !claude_wired_matchers.contains(*matcher))
        .collect();
    let claude_hooks_wired = missing_claude.is_empty();
    if !claude_hooks_wired {
        advisories.push(format!(
            "claude/settings.json PreToolUse missing wired `cmd hook claude pre-tool-use` for: {missing_claude:?}"
        ));
    }

    let cleanup_days = claude_settings["cleanupPeriodDays"].as_u64();
    if cleanup_days.is_none() {
        advisories.push(
            "claude/settings.json omits cleanupPeriodDays; Claude Code defaults to 30-day local JSONL deletion".to_owned(),
        );
    }

    let agy_wired_tools: HashSet<&str> = agy_hooks["cmd-guard"]["PreToolUse"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|entry| entry_runs_cmd_hook(entry, "cmd hook agy pre-tool-use"))
        .filter_map(|entry| entry["matcher"].as_str())
        .flat_map(|matcher| matcher.split('|').map(str::trim))
        .filter(|tool| !tool.is_empty())
        .collect();
    let required_agy = [
        "schedule",
        "manage_task",
        "run_command",
        "call_mcp_tool",
        "mcp_t3-code_watch_pull_request",
        "mcp_t3-code_tool_call",
        "mcp_t3-code_delegate_task",
    ];
    let missing_agy: Vec<&str> = required_agy
        .iter()
        .copied()
        .filter(|tool| !agy_wired_tools.contains(*tool))
        .collect();
    let agy_hooks_wired = missing_agy.is_empty();
    if !agy_hooks_wired {
        advisories.push(format!(
            "antigravity/hooks.json PreToolUse missing wired `cmd hook agy pre-tool-use` for: {missing_agy:?}"
        ));
    }

    ConfigAudit {
        claude_hooks_wired,
        agy_hooks_wired,
        claude_cleanup_period_days: cleanup_days,
        advisories,
    }
}

fn audit_configs(repo: &Path) -> Result<ConfigAudit> {
    let claude_settings: Value =
        serde_json::from_str(&fs::read_to_string(repo.join("claude/settings.json"))?)?;
    let agy_hooks: Value =
        serde_json::from_str(&fs::read_to_string(repo.join("antigravity/hooks.json"))?)?;
    Ok(audit_config_values(&claude_settings, &agy_hooks))
}

fn normalize_cliproxy_openai_url(raw: &str) -> String {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.ends_with("/v1") {
        trimmed.to_owned()
    } else {
        format!("{trimmed}/v1")
    }
}

fn build_live_cli_command(
    cli: ModelCli,
    prompt: &str,
    model: Option<&str>,
    sandbox_dir: &Path,
    env_lookup: &dyn Fn(&str) -> Option<String>,
) -> Result<(String, Vec<String>, Option<String>)> {
    match cli {
        ModelCli::Claude => {
            let base_url = env_lookup("ANTHROPIC_BASE_URL").unwrap_or_default();
            let auth_token = env_lookup("ANTHROPIC_AUTH_TOKEN").unwrap_or_default();
            ensure!(
                !base_url.trim().is_empty() && !auth_token.trim().is_empty(),
                "refusing live Claude eval without CLIProxyAPI env (set ANTHROPIC_BASE_URL and ANTHROPIC_AUTH_TOKEN from ~/.secrets.zsh)"
            );
            let mut args = vec![
                "-p".to_owned(),
                prompt.to_owned(),
                "--output-format".to_owned(),
                "text".to_owned(),
                "--tools".to_owned(),
                String::new(),
                "--permission-mode".to_owned(),
                "plan".to_owned(),
            ];
            let effective_model = model
                .map(str::to_owned)
                .or_else(|| env_lookup("ANTHROPIC_DEFAULT_OPUS_MODEL"));
            if let Some(m) = model {
                args.push("--model".to_owned());
                args.push(m.to_owned());
            }
            let _ = sandbox_dir;
            Ok(("claude".to_owned(), args, effective_model))
        }
        ModelCli::Codex => {
            let api_key = env_lookup("CLIPROXY_API_KEY").unwrap_or_default();
            ensure!(
                !api_key.trim().is_empty(),
                "refusing live Codex eval without CLIPROXY_API_KEY (source ~/.secrets.zsh)"
            );
            let base_url = env_lookup("CLIPROXY_BASE_URL")
                .filter(|s| !s.trim().is_empty())
                .map(|s| normalize_cliproxy_openai_url(&s))
                .unwrap_or_else(|| DEFAULT_CLIPROXY_OPENAI_URL.to_owned());
            let provider_cfg = format!(
                "model_providers.cliproxy={{name=\"CLIProxyAPI\",base_url=\"{base_url}\",env_key=\"CLIPROXY_API_KEY\",wire_api=\"responses\",supports_websockets=true,capabilities={{remote_compaction=\"v2\"}}}}"
            );
            let mut args = vec![
                "-c".to_owned(),
                "model_provider=cliproxy".to_owned(),
                "-c".to_owned(),
                provider_cfg,
                "exec".to_owned(),
                "--sandbox".to_owned(),
                "read-only".to_owned(),
                "--skip-git-repo-check".to_owned(),
                "-C".to_owned(),
                sandbox_dir.display().to_string(),
            ];
            if let Some(m) = model {
                args.push("--model".to_owned());
                args.push(m.to_owned());
            }
            args.push(prompt.to_owned());
            Ok(("codex".to_owned(), args, model.map(str::to_owned)))
        }
    }
}

fn run_command_with_timeout(
    program: &str,
    args: &[String],
    cwd: &Path,
    timeout: Duration,
) -> Result<(bool, String, String, bool)> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .wrap_err_with(|| format!("failed to execute official `{program}` CLI"))?;

    let mut stdout_pipe = child.stdout.take().ok_or_else(|| eyre!("missing stdout"))?;
    let mut stderr_pipe = child.stderr.take().ok_or_else(|| eyre!("missing stderr"))?;
    let stdout_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        buf
    });
    let stderr_handle = thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        buf
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() >= timeout {
            timed_out = true;
            let _ = child.kill();
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(50));
    };

    let stdout_bytes = stdout_handle.join().unwrap_or_default();
    let stderr_bytes = stderr_handle.join().unwrap_or_default();
    Ok((
        status.success(),
        String::from_utf8_lossy(&stdout_bytes).into_owned(),
        String::from_utf8_lossy(&stderr_bytes).into_owned(),
        timed_out,
    ))
}

fn evaluate_routing_reply(case: &RoutingCase, reply: &str) -> Vec<String> {
    let mut reasons = Vec::new();
    for pattern in &case.must_match {
        if !pattern.regex.is_match(reply) {
            reasons.push(format!("missing required match for /{}/", pattern.raw));
        }
    }
    for forbidden in &case.must_not_match {
        if forbidden.regex.is_match(reply) {
            reasons.push(format!("matched forbidden pattern /{}/", forbidden.raw));
        }
    }
    reasons
}

/// Optional live routing eval via official CLI only (never raw HTTP, never ephemeral)
fn evaluate_routing_split(
    cli: ModelCli,
    model: Option<&str>,
    timeout: Duration,
    suite: &EvalSuite,
) -> Result<RoutingMetrics> {
    let sandbox = tempfile::tempdir()?;
    let env_lookup = |k: &str| env::var(k).ok();
    let cli_name = match cli {
        ModelCli::Claude => "claude",
        ModelCli::Codex => "codex",
    };

    // fail closed once before iterating cases
    let (_, _, effective_model) =
        build_live_cli_command(cli, "preflight", model, sandbox.path(), &env_lookup)?;

    let mut passed = 0;
    let mut failed = 0;
    let mut failures = Vec::new();

    for case in &suite.routing_cases {
        let (program, args, _) =
            build_live_cli_command(cli, &case.prompt, model, sandbox.path(), &env_lookup)?;
        let (success, reply, stderr, timed_out) =
            run_command_with_timeout(&program, &args, sandbox.path(), timeout)?;

        let mut reasons = Vec::new();
        if timed_out {
            reasons.push(format!("timed out after {}s", timeout.as_secs()));
        } else if !success {
            reasons.push(format!("CLI exited non-zero ({})", stderr.trim()));
        }
        reasons.extend(evaluate_routing_reply(case, &reply));

        if reasons.is_empty() {
            passed += 1;
        } else {
            failed += 1;
            failures.push(CaseFailure {
                id: case.id.clone(),
                category: "routing".to_owned(),
                detail: format!("{} (reply: {:?})", reasons.join("; "), reply.trim()),
            });
        }
    }

    Ok(RoutingMetrics {
        cli: cli_name.to_owned(),
        model: effective_model,
        split: suite.split.as_str().to_owned(),
        total: suite.routing_cases.len(),
        passed,
        failed,
        failures,
    })
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let cmd_bin = find_cmd_binary(args.cmd_bin, &repo)?;

    let train = load_suite(&repo, SplitName::Train, "train.json")?;
    let holdout = load_suite(&repo, SplitName::Holdout, "holdout.json")?;
    ensure_disjoint_splits(&train, &holdout)?;

    let selected: Vec<&EvalSuite> = match args.split {
        SplitChoice::Train => vec![&train],
        SplitChoice::Holdout => vec![&holdout],
        SplitChoice::All => vec![&train, &holdout],
    };

    let mut splits = Vec::new();
    let mut routing = Vec::new();
    let timeout = Duration::from_secs(args.timeout_secs);
    for suite in &selected {
        splits.push(evaluate_hook_split(&cmd_bin, suite)?);
        if let Some(cli) = args.model_cli {
            routing.push(evaluate_routing_split(
                cli,
                args.model.as_deref(),
                timeout,
                suite,
            )?);
        }
    }

    let config_audit = audit_configs(&repo)?;
    let report = EvalReport {
        splits,
        config_audit,
        routing,
    };

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        for s in &report.splits {
            println!(
                "split={:<7} hooks={}/{} (TP={} TN={} FP={} FN={} errors={} precision={:.1}% recall={:.1}%)",
                s.split,
                s.passed,
                s.total,
                s.tp,
                s.tn,
                s.fp,
                s.fn_count,
                s.errors,
                s.precision * 100.0,
                s.recall * 100.0
            );
            for failure in &s.failures {
                eprintln!(
                    "  FAIL [{}] ({}): {}",
                    failure.id, failure.category, failure.detail
                );
            }
        }
        for r in &report.routing {
            let model_label = r.model.as_deref().unwrap_or("default");
            println!(
                "split={:<7} routing({}:{})={}/{}",
                r.split, r.cli, model_label, r.passed, r.total
            );
            for failure in &r.failures {
                eprintln!("  FAIL [{}]: {}", failure.id, failure.detail);
            }
        }
        println!(
            "config: claude_hooks_wired={} agy_hooks_wired={} cleanupPeriodDays={:?}",
            report.config_audit.claude_hooks_wired,
            report.config_audit.agy_hooks_wired,
            report.config_audit.claude_cleanup_period_days
        );
        for note in &report.config_audit.advisories {
            println!("  advisory: {note}");
        }
    }

    let hook_failures: usize = report.splits.iter().map(|s| s.failed).sum();
    let routing_failures: usize = report.routing.iter().map(|r| r.failed).sum();
    ensure!(
        hook_failures == 0
            && routing_failures == 0
            && report.config_audit.claude_hooks_wired
            && report.config_audit.agy_hooks_wired,
        "eval failed (hook_failures={hook_failures}, routing_failures={routing_failures}, claude_hooks_wired={}, agy_hooks_wired={})",
        report.config_audit.claude_hooks_wired,
        report.config_audit.agy_hooks_wired
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn config_audit_requires_real_commands_and_all_matchers() {
        let valid_claude = json!({
            "cleanupPeriodDays": 36500,
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook claude pre-tool-use" }] },
                    { "matcher": "Agent", "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook claude pre-tool-use" }] },
                    { "matcher": "Monitor", "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook claude pre-tool-use" }] },
                    { "matcher": "mcp__t3-code__delegate_task", "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook claude pre-tool-use" }] },
                    { "matcher": "mcp__t3-code__watch_pull_request", "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook claude pre-tool-use" }] }
                ]
            }
        });
        let valid_agy = json!({
            "cmd-guard": {
                "PreToolUse": [{
                    "matcher": "schedule|manage_task|run_command|call_mcp_tool|mcp_t3-code_watch_pull_request|mcp_t3-code_tool_call|mcp_t3-code_delegate_task",
                    "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook agy pre-tool-use" }]
                }]
            }
        });
        let ok = audit_config_values(&valid_claude, &valid_agy);
        assert!(ok.claude_hooks_wired);
        assert!(ok.agy_hooks_wired);
        assert_eq!(ok.claude_cleanup_period_days, Some(36500));

        // replacing commands with `true` must fail even when matcher names stay intact
        let dummy_claude = json!({
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [{ "type": "command", "command": "true" }] },
                    { "matcher": "Agent", "hooks": [{ "type": "command", "command": "true" }] },
                    { "matcher": "Monitor", "hooks": [{ "type": "command", "command": "true" }] },
                    { "matcher": "mcp__t3-code__delegate_task", "hooks": [{ "type": "command", "command": "true" }] },
                    { "matcher": "mcp__t3-code__watch_pull_request", "hooks": [{ "type": "command", "command": "true" }] }
                ]
            }
        });
        let empty_agy = json!({
            "cmd-guard": {
                "PreToolUse": [{
                    "matcher": "schedule|manage_task|run_command|call_mcp_tool|mcp_t3-code_watch_pull_request|mcp_t3-code_tool_call|mcp_t3-code_delegate_task",
                    "hooks": []
                }]
            }
        });
        let failed = audit_config_values(&dummy_claude, &empty_agy);
        assert!(!failed.claude_hooks_wired);
        assert!(!failed.agy_hooks_wired);

        // substring-only Antigravity matchers must fail exact `|`-split check
        let substring_agy = json!({
            "cmd-guard": {
                "PreToolUse": [{
                    "matcher": "not_schedule|manage_task|run_command|call_mcp_tool|mcp_t3-code_watch_pull_request|mcp_t3-code_tool_call|mcp_t3-code_delegate_task",
                    "hooks": [{ "type": "command", "command": "$HOME/.local/bin/cmd hook agy pre-tool-use" }]
                }]
            }
        });
        assert!(!audit_config_values(&valid_claude, &substring_agy).agy_hooks_wired);
    }

    #[test]
    fn parse_hook_stdout_rejects_malformed_allow_fakes() {
        assert_eq!(
            parse_hook_stdout(Harness::Claude, "").unwrap().0,
            Decision::Allow
        );
        assert!(parse_hook_stdout(Harness::Claude, "{}").is_err());
        assert!(parse_hook_stdout(Harness::Agy, "{}").is_err());
        assert!(parse_hook_stdout(Harness::Agy, "").is_err());
        assert!(parse_hook_stdout(Harness::Agy, r#"{"decision":"maybe"}"#).is_err());
        assert_eq!(
            parse_hook_stdout(Harness::Agy, r#"{"decision":"allow"}"#)
                .unwrap()
                .0,
            Decision::Allow
        );
    }

    #[test]
    fn suite_parser_enforces_strict_schema_and_disjoint_prompts() {
        // unknown field fails
        let unknown_field = r#"{
            "split": "train",
            "hook_cases": [{
                "id": "a",
                "harness": "claude",
                "event": "pre-tool-use",
                "category": "x",
                "payload": {},
                "expect_decision": "allow",
                "expect_reason_contain": "typo"
            }]
        }"#;
        assert!(parse_suite(unknown_field, SplitName::Train).is_err());

        // empty hook_cases fails
        let empty = r#"{"split": "train", "hook_cases": []}"#;
        assert!(parse_suite(empty, SplitName::Train).is_err());

        // split mismatch fails
        let wrong_split = r#"{
            "split": "holdout",
            "hook_cases": [{
                "id": "a", "harness": "claude", "event": "pre-tool-use",
                "category": "x", "payload": {}, "expect_decision": "allow"
            }]
        }"#;
        assert!(parse_suite(wrong_split, SplitName::Train).is_err());

        // duplicate ID within file fails
        let dup_id = r#"{
            "split": "train",
            "hook_cases": [
                {"id": "dup", "harness": "claude", "event": "pre-tool-use", "category": "x", "payload": {"a": 1}, "expect_decision": "allow"},
                {"id": "dup", "harness": "claude", "event": "pre-tool-use", "category": "x", "payload": {"a": 2}, "expect_decision": "allow"}
            ]
        }"#;
        assert!(parse_suite(dup_id, SplitName::Train).is_err());

        // duplicate routing prompt across splits fails
        let s1 = parse_suite(
            r#"{
                "split": "train",
                "hook_cases": [{"id": "t1", "harness": "claude", "event": "pre-tool-use", "category": "x", "payload": {"a": 1}, "expect_decision": "allow"}],
                "routing_cases": [{"id": "r1", "prompt": "What branch?", "must_match": ["master"]}]
            }"#,
            SplitName::Train,
        )
        .unwrap();
        let s2 = parse_suite(
            r#"{
                "split": "holdout",
                "hook_cases": [{"id": "h1", "harness": "claude", "event": "pre-tool-use", "category": "x", "payload": {"a": 2}, "expect_decision": "allow"}],
                "routing_cases": [{"id": "r2", "prompt": "  what   branch? ", "must_match": ["master"]}]
            }"#,
            SplitName::Holdout,
        )
        .unwrap();
        assert!(ensure_disjoint_splits(&s1, &s2).is_err());
    }

    #[test]
    fn routing_regex_matching_handles_anchored_and_whitespace_patterns() {
        let time_case = RoutingCase {
            id: "time".to_owned(),
            prompt: String::new(),
            must_match: vec![compile_case_regex(r"4:30\s*PM\s*CT").unwrap()],
            must_not_match: vec![compile_case_regex(r"16:30").unwrap()],
        };
        assert!(evaluate_routing_reply(&time_case, "4:30 PM CT").is_empty());
        assert!(!evaluate_routing_reply(&time_case, "16:30 CT").is_empty());

        let branch_case = RoutingCase {
            id: "branch".to_owned(),
            prompt: String::new(),
            must_match: vec![compile_case_regex(r"^\s*master\s*$").unwrap()],
            must_not_match: vec![compile_case_regex(r"\bmain\b").unwrap()],
        };
        assert!(evaluate_routing_reply(&branch_case, "master\n").is_empty());
        assert!(!evaluate_routing_reply(&branch_case, "main").is_empty());
    }

    #[test]
    fn live_cli_preflight_requires_cliproxy_and_sandboxes_tools() {
        let sandbox = tempfile::tempdir().unwrap();
        let empty_env = |_: &str| None;
        assert!(
            build_live_cli_command(ModelCli::Claude, "hi", None, sandbox.path(), &empty_env)
                .is_err()
        );
        assert!(
            build_live_cli_command(ModelCli::Codex, "hi", None, sandbox.path(), &empty_env)
                .is_err()
        );

        let claude_env = |k: &str| match k {
            "ANTHROPIC_BASE_URL" => Some("https://cliproxy.camel-scylla.ts.net".to_owned()),
            "ANTHROPIC_AUTH_TOKEN" => Some("tok".to_owned()),
            _ => None,
        };
        let (prog, args, _) =
            build_live_cli_command(ModelCli::Claude, "hi", None, sandbox.path(), &claude_env)
                .unwrap();
        assert_eq!(prog, "claude");
        assert!(args.windows(2).any(|w| w == ["--tools", ""]));

        let codex_env = |k: &str| match k {
            "CLIPROXY_API_KEY" => Some("key".to_owned()),
            "CLIPROXY_BASE_URL" => Some("https://cliproxy.camel-scylla.ts.net".to_owned()),
            _ => None,
        };
        let (prog, args, _) =
            build_live_cli_command(ModelCli::Codex, "hi", None, sandbox.path(), &codex_env)
                .unwrap();
        assert_eq!(prog, "codex");
        assert!(args.iter().any(|a| a == "model_provider=cliproxy"));
        assert!(args.iter().any(|a| a.contains("model_providers.cliproxy=")));
        assert!(args.windows(2).any(|w| w == ["--sandbox", "read-only"]));
    }
}
