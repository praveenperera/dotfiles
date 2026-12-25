//! Reproducible eval harness for dotfiles skills, rules, settings, and hooks.
//!
//! Runs deterministic offline checks ($0) by default across disjoint `train` and
//! `holdout` splits, and optionally runs live routing evals through official
//! `claude` or `codex` CLIs (never raw HTTP to CLIProxyAPI, never `--ephemeral`
//! or `--no-session-persistence`).

use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use clap::{Parser, ValueEnum};
use eyre::{ensure, eyre, Result, WrapErr};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Parser)]
#[command(
    name = "eval_skills",
    about = "Evaluate dotfiles hooks, rules, and skills"
)]
struct Args {
    /// Which split to evaluate
    #[arg(long, value_enum, default_value_t = SplitChoice::All)]
    split: SplitChoice,
    /// Emit machine-readable JSON instead of human summary
    #[arg(long)]
    json: bool,
    /// Optional official CLI for live routing evals (never raw HTTP)
    #[arg(long, value_enum)]
    model_cli: Option<ModelCli>,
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

#[derive(Debug, Deserialize)]
struct EvalSuite {
    split: String,
    hook_cases: Vec<HookCase>,
    #[serde(default)]
    routing_cases: Vec<RoutingCase>,
}

#[derive(Debug, Deserialize)]
struct HookCase {
    id: String,
    harness: String,
    event: String,
    category: String,
    payload: Value,
    expect_decision: String,
    #[serde(default)]
    expect_reason_contains: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RoutingCase {
    id: String,
    prompt: String,
    must_match: Vec<String>,
    #[serde(default)]
    must_not_match: Vec<String>,
}

#[derive(Debug, Serialize)]
struct SplitMetrics {
    split: String,
    total: usize,
    passed: usize,
    failed: usize,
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

fn find_cmd_binary(explicit: Option<PathBuf>, repo: &Path) -> Result<PathBuf> {
    if let Some(path) = explicit {
        ensure!(path.is_file(), "cmd binary not found at {}", path.display());
        return Ok(path);
    }
    if let Some(env_bin) = std::env::var_os("CARGO_BIN_EXE_cmd").map(PathBuf::from) {
        if env_bin.is_file() {
            return Ok(env_bin);
        }
    }
    let exe = std::env::current_exe()?;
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

fn run_hook_case(cmd_bin: &Path, home: &Path, case: &HookCase) -> Result<(String, String)> {
    let stdin_json = serde_json::to_string(&case.payload)?;
    let mut child = Command::new(cmd_bin)
        .args(["hook", &case.harness, &case.event])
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
    let trimmed = stdout.trim();

    match case.harness.as_str() {
        "claude" => {
            if trimmed.is_empty() {
                return Ok(("allow".to_owned(), String::new()));
            }
            let value: Value = serde_json::from_str(trimmed)
                .wrap_err_with(|| format!("invalid Claude hook JSON: {trimmed}"))?;
            let decision = value["hookSpecificOutput"]["permissionDecision"]
                .as_str()
                .unwrap_or("allow")
                .to_owned();
            let reason = value["hookSpecificOutput"]["permissionDecisionReason"]
                .as_str()
                .unwrap_or("")
                .to_owned();
            Ok((decision, reason))
        }
        "agy" => {
            let value: Value = serde_json::from_str(trimmed)
                .wrap_err_with(|| format!("invalid Antigravity hook JSON: {trimmed}"))?;
            let decision = value["decision"].as_str().unwrap_or("allow").to_owned();
            let reason = value["reason"].as_str().unwrap_or("").to_owned();
            Ok((decision, reason))
        }
        other => Err(eyre!("unsupported harness '{other}'")),
    }
}

fn evaluate_hook_split(cmd_bin: &Path, suite: &EvalSuite) -> Result<SplitMetrics> {
    let home = tempfile::tempdir()?;
    let mut passed = 0;
    let mut failed = 0;
    let mut tp = 0;
    let mut tn = 0;
    let mut fp = 0;
    let mut fn_count = 0;
    let mut failures = Vec::new();

    for case in &suite.hook_cases {
        let (actual_decision, reason) = run_hook_case(cmd_bin, home.path(), case)
            .wrap_err_with(|| format!("case {}", case.id))?;
        let expect_deny = case.expect_decision == "deny";
        let actual_deny = actual_decision == "deny";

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
                case.expect_decision, actual_decision, reason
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
        split: suite.split.clone(),
        total: suite.hook_cases.len(),
        passed,
        failed,
        tp,
        tn,
        fp,
        fn_count,
        precision,
        recall,
        failures,
    })
}

fn audit_configs(repo: &Path) -> Result<ConfigAudit> {
    let mut advisories = Vec::new();

    let claude_settings: Value =
        serde_json::from_str(&fs::read_to_string(repo.join("claude/settings.json"))?)?;
    let claude_matchers: HashSet<String> = claude_settings["hooks"]["PreToolUse"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["matcher"].as_str().map(str::to_owned))
        .collect();
    let required_claude = [
        "Bash",
        "Agent",
        "mcp__t3-code__delegate_task",
        "mcp__t3-code__watch_pull_request",
    ];
    let claude_hooks_wired = required_claude
        .iter()
        .all(|matcher| claude_matchers.contains(*matcher));
    if !claude_hooks_wired {
        advisories.push(format!(
            "claude/settings.json missing one or more required PreToolUse matchers: {required_claude:?}"
        ));
    }

    let cleanup_days = claude_settings["cleanupPeriodDays"].as_u64();
    if cleanup_days.is_none() {
        advisories.push(
            "claude/settings.json omits cleanupPeriodDays; Claude Code defaults to 30-day local JSONL deletion".to_owned(),
        );
    }

    let agy_hooks: Value =
        serde_json::from_str(&fs::read_to_string(repo.join("antigravity/hooks.json"))?)?;
    let agy_matcher = agy_hooks["cmd-guard"]["PreToolUse"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|entry| entry["matcher"].as_str())
        .unwrap_or("");
    let agy_hooks_wired = [
        "schedule",
        "manage_task",
        "run_command",
        "mcp_t3-code_delegate_task",
    ]
    .iter()
    .all(|tool| agy_matcher.contains(tool));
    if !agy_hooks_wired {
        advisories.push(
            "antigravity/hooks.json PreToolUse matcher missing one or more guarded tools"
                .to_owned(),
        );
    }

    Ok(ConfigAudit {
        claude_hooks_wired,
        agy_hooks_wired,
        claude_cleanup_period_days: cleanup_days,
        advisories,
    })
}

/// Optional live routing eval via official CLI only (never raw HTTP, never ephemeral)
fn evaluate_routing_split(cli: ModelCli, suite: &EvalSuite) -> Result<RoutingMetrics> {
    let mut passed = 0;
    let mut failed = 0;
    let mut failures = Vec::new();
    let cli_name = match cli {
        ModelCli::Claude => "claude",
        ModelCli::Codex => "codex",
    };

    for case in &suite.routing_cases {
        let output = match cli {
            ModelCli::Claude => Command::new("claude")
                .args(["-p", &case.prompt, "--output-format", "text"])
                .output()
                .wrap_err("failed to execute official `claude` CLI")?,
            ModelCli::Codex => Command::new("codex")
                .args(["exec", &case.prompt])
                .output()
                .wrap_err("failed to execute official `codex` CLI")?,
        };

        let reply = String::from_utf8_lossy(&output.stdout).to_string();
        let lower = reply.to_ascii_lowercase();
        let mut reasons = Vec::new();

        if !output.status.success() {
            reasons.push(format!("CLI exited with {}", output.status));
        }
        for pattern in &case.must_match {
            let matched = pattern
                .split('|')
                .any(|alt| lower.contains(&alt.trim_matches(['^', '$']).to_ascii_lowercase()));
            if !matched {
                reasons.push(format!("missing required token matching {pattern:?}"));
            }
        }
        for forbidden in &case.must_not_match {
            if lower.contains(&forbidden.to_ascii_lowercase()) {
                reasons.push(format!("contained forbidden token {forbidden:?}"));
            }
        }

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
        split: suite.split.clone(),
        total: suite.routing_cases.len(),
        passed,
        failed,
        failures,
    })
}

fn load_suite(repo: &Path, filename: &str) -> Result<EvalSuite> {
    let path = repo.join("agents/evals").join(filename);
    let raw = fs::read_to_string(&path).wrap_err_with(|| path.display().to_string())?;
    serde_json::from_str(&raw).wrap_err_with(|| path.display().to_string())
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
        .map(|c| format!("{}:{}", c.harness, c.payload))
        .collect();
    for case in &holdout.hook_cases {
        let key = format!("{}:{}", case.harness, case.payload);
        ensure!(
            !train_payloads.contains(&key),
            "holdout case '{}' duplicates a training payload",
            case.id
        );
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let cmd_bin = find_cmd_binary(args.cmd_bin, &repo)?;

    let train = load_suite(&repo, "train.json")?;
    let holdout = load_suite(&repo, "holdout.json")?;
    ensure_disjoint_splits(&train, &holdout)?;

    let selected: Vec<&EvalSuite> = match args.split {
        SplitChoice::Train => vec![&train],
        SplitChoice::Holdout => vec![&holdout],
        SplitChoice::All => vec![&train, &holdout],
    };

    let mut splits = Vec::new();
    let mut routing = Vec::new();
    for suite in &selected {
        splits.push(evaluate_hook_split(&cmd_bin, suite)?);
        if let Some(cli) = args.model_cli {
            routing.push(evaluate_routing_split(cli, suite)?);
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
                "split={:<7} hooks={}/{} (TP={} TN={} FP={} FN={} precision={:.1}% recall={:.1}%)",
                s.split,
                s.passed,
                s.total,
                s.tp,
                s.tn,
                s.fp,
                s.fn_count,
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
            println!(
                "split={:<7} routing({})={}/{}",
                r.split, r.cli, r.passed, r.total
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
        "eval failed (hook_failures={hook_failures}, routing_failures={routing_failures})"
    );
    Ok(())
}
