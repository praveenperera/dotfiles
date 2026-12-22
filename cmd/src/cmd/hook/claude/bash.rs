//! Checks on the Bash tool: CI waits held in the turn, background commands an
//! agent will wait on, the timeout and registration of a background
//! `homebased wait`, commit subjects without a blank line before the body,
//! and process kills by name or pattern, locally or through ssh or homebased

use clap::Parser;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use super::commit;
use super::shell::{file_name, Command, Script};
use super::text::{mentions_homebased_wait, starts_line_with_homebased_wait};
use super::{recommend, Decision, HookInput, Host};
use crate::cmd::main_cmd::{Cmd, MainCmd};
use crate::cmd::ship::ShipCmd;

/// The Bash tool's input
#[derive(Debug, Deserialize)]
struct BashInput {
    command: String,
    #[serde(default, deserialize_with = "only_true")]
    run_in_background: bool,
    /// milliseconds; anything but a whole number reads as unset
    #[serde(default, deserialize_with = "whole_number")]
    timeout: Option<u64>,
}

/// Reads `true` as true and any other value as false, as the jq check did
pub(in crate::cmd::hook) fn only_true<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<bool, D::Error> {
    Ok(Value::deserialize(deserializer)? == Value::Bool(true))
}

/// Reads a JSON whole number, and any other value as unset, so a malformed
/// timeout never blocks a call
pub(in crate::cmd::hook) fn whole_number<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<u64>, D::Error> {
    // a model sometimes quotes the number
    Ok(match Value::deserialize(deserializer)? {
        Value::String(text) => text.trim().parse().ok(),
        value => value.as_u64(),
    })
}

/// The Bash tool's result, of which only the background task id matters here
#[derive(Debug, Deserialize)]
struct BashResponse {
    #[serde(rename = "backgroundTaskId")]
    background_task_id: Option<String>,
}

pub fn background_reason() -> String {
    format!(
        "For a command you will wait on, such as a build, test suite, download, or data pull, submit it as a homebased task and run `{}` as a background Bash command with `timeout: {}`, then pass its task id to `t3_background_wait`, or run it as foreground Bash if it takes under about 10 minutes. For a process you will not wait on, such as a dev server, proxy, or emulator, start it with `{}` (or `--ready-line <regex>` in place of `--port`): it returns once the service is ready, stops when this thread settles, and reports if it dies.",
        recommend::WAIT,
        recommend::WAIT_TIMEOUT_MS,
        recommend::SERVICE_START,
    )
}

pub fn wait_timeout_reason() -> String {
    format!(
        "Give a background `{}` `timeout: {}`, Claude Code's maximum. The wait picks its own limit: with no event it exits after 55 minutes, inside the hour-long prompt cache, and prints the command that starts it again. A shorter Bash timeout kills it before then, and leaving it out gives the 30-minute default. For work expected to take over an hour, run `{}` as an ordinary foreground command instead and end the turn: it exits at once, and the thread wakes on the final event. A T3 subagent cannot sleep that way, so long work belongs in a child thread.",
        recommend::WAIT,
        recommend::WAIT_TIMEOUT_MS,
        recommend::WAIT_LONG,
    )
}

/// T3 Code files a background Bash under the `command` kind, which holds a
/// thread in Waiting only once it is registered with `t3_background_wait`, and a
/// long command run that way still dies with the 2-hour Bash timeout. Long work
/// goes to homebased, and the one background command allowed is the
/// `homebased wait --next` that waits on it. A process nobody waits on, such
/// as a dev server, goes to `homebased service start`, which stops it when the
/// thread settles instead of leaving it running
pub fn background_wait(input: &HookInput) -> Decision {
    let Some(bash) = input.tool_input::<BashInput>() else {
        return Decision::Allow;
    };

    if !bash.run_in_background || starts_line_with_homebased_wait(&bash.command) {
        return Decision::Allow;
    }

    Decision::Deny(background_reason())
}

/// `homebased wait --next` exits on its own limit, chosen so each wake-up of
/// a T3 Claude session lands inside its hour-long prompt cache. A Bash timeout below that, including Claude
/// Code's 30-minute default, kills the wait first and leaves the agent to
/// guess how to start it again
pub fn wait_timeout(input: &HookInput) -> Decision {
    let Some(bash) = input.tool_input::<BashInput>() else {
        return Decision::Allow;
    };

    let too_short = bash
        .timeout
        .is_none_or(|timeout| timeout < recommend::WAIT_TIMEOUT_MS);

    if bash.run_in_background && too_short && starts_line_with_homebased_wait(&bash.command) {
        return Decision::Deny(wait_timeout_reason());
    }

    Decision::Allow
}

pub fn ci_wait_reason() -> String {
    format!(
        "Do not wait on CI or a release run inside the turn. Submit the wait as a homebased task and end the turn: `{} [--greptile]` for a PR, or `{}` for a workflow run such as a release. In a T3 thread, then run `{}` as a background Bash command with `timeout: 7200000` and pass its task id to `t3_background_wait`. Both print one line when done; read it with `{}`. For a one-shot status check, drop the watch or sleep.",
        recommend::WATCH_PR_TASK,
        recommend::WATCH_RUN_TASK,
        recommend::WAIT,
        recommend::TASK_LOG,
    )
}

/// Whether `command` blocks on CI or a release run inside the turn
pub(in crate::cmd::hook) fn is_ci_wait(command: &str) -> bool {
    let script = Script::parse(command);

    // a wait handed to homebased is one of its arguments, never a command that
    // runs here, so a submission needs no exemption and cannot cover another
    // command on the same line
    let polls = script.runs(|command| command.program() == "sleep") && script.runs(calls_gh_ci);
    script.runs(watches_ci) || polls
}

/// A CI or release wait run in the turn, such as `gh run watch` or a sleep loop
/// around `gh pr checks`, holds the thread for as long as CI takes, and agents
/// chain 10-minute foreground chunks to get around the Bash timeout. CI time is
/// unknown up front, so unlike builds there is no foreground carve-out
///
/// Only commands that run count, so `grep`, `echo`, `git commit -m`, or a
/// heredoc body that names a wait is fine
pub fn ci_wait(input: &HookInput) -> Decision {
    let Some(bash) = input.tool_input::<BashInput>() else {
        return Decision::Allow;
    };

    if is_ci_wait(&bash.command) {
        return Decision::Deny(ci_wait_reason());
    }

    Decision::Allow
}

pub const COMMIT_SUBJECT_REASON: &str = "This commit message has no blank line after its subject, so git would show the whole first paragraph as the subject. Put an empty line between the subject and the body, then commit again.";

/// Whether `command` runs a `git commit` whose message puts the body right
/// after the subject without a blank line
pub(in crate::cmd::hook) fn has_joined_commit_subject(command: &str) -> bool {
    // most calls never commit, so skip the parse for them
    if !command.contains("commit") {
        return false;
    }

    Script::parse(command)
        .invocations()
        .filter_map(|command| commit::message(&command))
        .any(commit::joins_subject)
}

/// Agents writing a commit message in a heredoc sometimes put the body on the
/// line right after the subject, about one Opus commit in 75 in late 2026, and
/// git then shows the whole first paragraph as the subject. The commit guide
/// already asks for the blank line, and fixing it after a push takes a
/// force-push, so this stops the commit before it lands
pub fn commit_subject(input: &HookInput) -> Decision {
    let Some(bash) = input.tool_input::<BashInput>() else {
        return Decision::Allow;
    };

    match has_joined_commit_subject(&bash.command) {
        true => Decision::Deny(COMMIT_SUBJECT_REASON.to_owned()),
        false => Decision::Allow,
    }
}

/// A command that blocks until CI or a run ends
fn watches_ci(command: &Command) -> bool {
    match command.program() {
        "gh" => {
            command.starts_with(&["run", "watch"])
                || (command.starts_with(&["pr", "checks"])
                    && command.args().any(|arg| arg.starts_with("--watch")))
        }
        // parsed with cmd's own parser, so aliases such as `cmd sh wp 5` match too
        "cmd" => {
            let words = std::iter::once("cmd").chain(command.args());
            matches!(
                Cmd::try_parse_from(words),
                Ok(Cmd {
                    subcommand: MainCmd::Ship {
                        subcommand: ShipCmd::WatchPr(_) | ShipCmd::WatchRun(_)
                    }
                })
            )
        }
        _ => false,
    }
}

/// A `gh` call that reads CI state, which a `sleep` beside it turns into a poll
///
/// Other `gh` calls in a sleep loop, such as waiting out the API rate limit,
/// an async merge, or a push retry, wait on GitHub but not on CI
fn calls_gh_ci(command: &Command) -> bool {
    if command.program() != "gh" {
        return false;
    }

    let names_ci = || {
        command
            .args()
            .any(|arg| CI_API_PATHS.iter().any(|path| arg.contains(path)))
    };
    let mut args = command.args();
    match (args.next(), args.next()) {
        (Some("run"), Some("view" | "list")) | (Some("pr"), Some("checks")) => true,
        (Some("pr"), Some("view")) | (Some("api"), _) => names_ci(),
        _ => false,
    }
}

/// Parts of a `gh api` path or `gh pr view` field that read CI status
const CI_API_PATHS: &[&str] = &[
    "check-runs",
    "check-suites",
    "actions/runs",
    "actions/jobs",
    "/status",
    "statusCheckRollup",
];

pub fn pattern_kill_reason() -> String {
    format!(
        "Do not kill processes by name or pattern. `pkill` in any form, including `-x` and `-P`, `killall`, `fuser -k`, and `kill` with pids from `pgrep`, `ps`, `xargs`, or `$(...)` pick processes by matching text, which can also match the command line of the shell running it or another session process such as `systemd --user`, so the kill can reach this agent's own shell or session; one such kill restarted the whole user session. Signalling pid 1, 0, -1, or a negative process group, or naming systemd, is never allowed. The same holds for a command run on another machine through `ssh` or a homebased task. Look up the exact pids with `{}` in one call, check each one, then run `{}` with the literal pids in the next.",
        recommend::LIST_PIDS,
        recommend::KILL_PID,
    )
}

/// A `pgrep -f` loop that killed every match once killed `systemd --user` too,
/// since the pattern also matched the shell running the loop, and restarted the
/// whole user session. A kill must name its pids, which the agent looked up and
/// checked in an earlier call. `pkill` is denied in every form: a name match
/// such as `pkill -x bash` or `pkill node` and a parent match such as
/// `pkill -P <ppid>` can reach session processes just the same
///
/// A command `ssh` or a homebased task runs on another machine counts too,
/// since a pattern kill there can take down that machine's session, and so does
/// a heredoc a shell or `ssh` reads its commands from
///
/// Only commands that run count, so `grep pkill`, a commit message, or a heredoc
/// body fed to `cat` that names a kill is fine
pub fn pattern_kill(input: &HookInput) -> Decision {
    let Some(bash) = input.tool_input::<BashInput>() else {
        return Decision::Allow;
    };

    if kills_by_pattern(Script::parse(&bash.command)) {
        return Decision::Deny(pattern_kill_reason());
    }

    Decision::Allow
}

fn kills_by_pattern(script: Script) -> bool {
    let scripts = with_delegated(script);
    let commands = || scripts.iter().flat_map(Script::invocations);

    // a variable pid is fine on its own, as in `kill "$pid"`, but not when the
    // same command line looked it up, here or on another machine, as in
    // `for p in $(ssh worker-host pgrep x); do ssh worker-host kill $p; done`, since nobody
    // checked it
    match commands().map(|command| kill_kind(&command)).max() {
        Some(Kill::Forbidden) => true,
        Some(Kill::Derived) => commands().any(|command| PID_LOOKUPS.contains(&command.program())),
        _ => false,
    }
}

/// The script and every script it hands to another process to run: a
/// homebased task runs the words after `--` on this machine or another Fleet
/// machine, and `ssh` runs the words after its destination on the remote host,
/// where a pattern kill matches its own process just the same
fn with_delegated(script: Script) -> Vec<Script> {
    let mut scripts = vec![script];

    // each inner script is shorter than the one it came from, so this ends
    let mut at = 0;
    while let Some(script) = scripts.get(at) {
        let inner = script
            .invocations()
            .filter_map(|command| match command.program() {
                "homebased" => command.trailing_command(),
                "ssh" => command.remote_command(),
                _ => None,
            })
            .collect::<Vec<_>>();

        scripts.extend(inner);
        at += 1;
    }

    scripts
}

/// Programs that print pids for a pattern, a name, or a port
const PID_LOOKUPS: &[&str] = &["pgrep", "pidof", "ps", "lsof"];

/// Programs that signal processes
const KILLERS: &[&str] = &["kill", "pkill", "killall"];

/// How a command picks the processes it signals, ordered from safe to denied
/// so a script reads as its worst command
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kill {
    /// Signals nothing
    None,
    /// Names literal pids, `$!`, or job specs such as `%1`
    Explicit,
    /// Names pids through a variable
    Derived,
    /// Matches processes by name, command line, or parent through `pkill` or
    /// `killall`, by open file through `fuser -k`, takes pids from a
    /// substitution or a pipe, or targets pid 1, every process, a process
    /// group, or systemd
    Forbidden,
}

fn kill_kind(command: &Command) -> Kill {
    match command.program() {
        "killall" | "pkill" => Kill::Forbidden,
        // `fuser -km .` signals every process with a file open on the mount,
        // this agent's shell included
        "fuser" if command.args().any(kills_users) => Kill::Forbidden,
        "kill" => kill_targets(command)
            .into_iter()
            .map(kill_target)
            .max()
            .unwrap_or(Kill::None),
        // pids piped in, as in `pgrep x | xargs kill`; a false match such as
        // `xargs grep kill` is rare enough to deny
        "xargs" if command.args().any(|arg| KILLERS.contains(&file_name(arg))) => Kill::Forbidden,
        _ => Kill::None,
    }
}

/// Whether a `fuser` argument is `-k`, `--kill`, or a short flag group with it,
/// as in `-km`; signal names such as `-KILL` are upper case
fn kills_users(arg: &str) -> bool {
    match arg.strip_prefix("--") {
        Some(long) => long == "kill",
        None => arg.starts_with('-') && arg.contains('k'),
    }
}

/// The pid arguments of `kill`, after its signal and options
fn kill_targets<'a>(command: &'a Command) -> Vec<&'a str> {
    let mut args = command.args();
    let mut targets = Vec::new();
    let mut signal = false;

    while let Some(arg) = args.next() {
        match arg {
            "--" => {
                targets.extend(args.by_ref());
                break;
            }
            // `kill -l 9` lists signal names and signals nothing
            "-l" | "-L" | "--list" | "--table" => return Vec::new(),
            "-s" | "-n" | "--signal" => {
                args.next();
                signal = true;
            }
            // the first dash word is the signal, as in `kill -9 -1`, where `-1`
            // is every process
            arg if arg.starts_with('-') && !signal && targets.is_empty() => signal = true,
            arg => targets.push(arg),
        }
    }

    targets
}

fn kill_target(target: &str) -> Kill {
    let substituted = target.contains("$(") || target.contains('`');
    if substituted || target.starts_with('-') || target.contains("systemd") {
        return Kill::Forbidden;
    }

    if target == "$!" || target.starts_with('%') {
        return Kill::Explicit;
    }

    // 0 is this process group, 1 is init
    match target.parse::<u64>() {
        Ok(pid) if pid > 1 => Kill::Explicit,
        Ok(_) => Kill::Forbidden,
        Err(_) => Kill::Derived,
    }
}

/// T3 lists a thread under Waiting only after the background command that runs
/// `homebased wait` is registered with `t3_background_wait`; the command alone
/// leaves it running. Agents kept skipping that step, and a hook cannot call an
/// MCP tool, so this reminds the agent with the task id right after it starts
pub fn register_background_wait(input: &HookInput, host: &impl Host) -> Decision {
    let Some(bash) = input.tool_input::<BashInput>() else {
        return Decision::Allow;
    };

    // checked before the T3 check, which walks the process tree, since this runs
    // after every Bash call
    if !mentions_homebased_wait(&bash.command) {
        return Decision::Allow;
    }

    let task_id = BashResponse::deserialize(&input.tool_response)
        .ok()
        .and_then(|response| response.background_task_id)
        .filter(|id| !id.is_empty());

    match task_id {
        Some(id) if host.in_t3() => Decision::Context(format!(
            "Call `t3_background_wait` with taskIds [{}] now, before ending the turn, so T3 lists the thread under Waiting.",
            serde_json::to_string(&id).unwrap_or_default()
        )),
        _ => Decision::Allow,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::recommend;
    use super::super::tests::{decision, pre, Fixture};
    use super::super::{Decision, Event};
    use super::{
        background_reason, ci_wait_reason, pattern_kill_reason, wait_timeout_reason,
        COMMIT_SUBJECT_REASON,
    };

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Want {
        Allow,
        Ci,
        Background,
        Both,
        Kill,
        Subject,
    }

    fn want(want: Want) -> Decision {
        match want {
            Want::Allow => Decision::Allow,
            Want::Ci => Decision::Deny(ci_wait_reason()),
            Want::Background => Decision::Deny(background_reason()),
            Want::Both => {
                Decision::Deny(format!("{}\n\n{}", background_reason(), ci_wait_reason()))
            }
            Want::Kill => Decision::Deny(pattern_kill_reason()),
            Want::Subject => Decision::Deny(COMMIT_SUBJECT_REASON.to_owned()),
        }
    }

    fn check(rows: &[(&str, Want)], background: bool) {
        let host = Fixture::new(true);
        for &(command, expected) in rows {
            let stdin = pre(
                "Bash",
                // these rows are about what may run in the background, not the
                // wait's timeout, which has its own test
                json!({"command": command, "run_in_background": background, "timeout": recommend::WAIT_TIMEOUT_MS}),
            );
            assert_eq!(
                decision(Event::PreToolUse, &stdin, &host),
                want(expected),
                "{command:?}"
            );
        }
    }

    #[test]
    fn ci_waits_are_denied() {
        use Want::{Allow, Ci};

        check(
            &[
                ("cmd ship watch-pr 5", Ci),
                ("GH_TOKEN=x cmd ship watch-run release-cmd HEAD", Ci),
                ("bash -c 'cmd ship watch-run release-cmd HEAD'", Ci),
                ("sh -lc \"cmd ship watch-pr 5\"", Ci),
                ("~/.local/bin/cmd ship watch-pr 978", Ci),
                ("cmd sh wp 5", Ci),
                ("cmd ship wr release-cmd HEAD --repo o/r", Ci),
                (
                    "cmd sh watch-pr https://github.com/o/r/pull/5 --greptile",
                    Ci,
                ),
                ("while true; do gh pr checks 5; sleep 30; done", Ci),
                ("gh run watch 123", Ci),
                ("gh pr checks 5 --watch", Ci),
                ("gh pr checks 5 --watch --fail-fast", Ci),
                ("timeout 600 gh run watch 123", Ci),
                ("cd repo && gh run watch 1", Ci),
                ("true || gh run watch 1", Ci),
                ("gh run watch 1 | tail -1", Ci),
                ("cargo build 2>&1 && gh run watch 1", Ci),
                ("if true; then gh run watch 1; fi", Ci),
                ("if false; then :; else gh run watch 1; fi", Ci),
                ("sleep 60; gh api repos/o/r/actions/runs/1", Ci),
                ("for i in 1 2 3; do sleep 30 && gh run view 5; done", Ci),
                (
                    "bash -lc 'sleep 30; gh pr view 5 --json statusCheckRollup'",
                    Ci,
                ),
                ("sleep 30; gh api repos/o/r/commits/abc/check-runs", Ci),
                ("(gh run watch 1)", Ci),
                ("echo `gh run watch 1`", Ci),
                ("echo \"$(gh run watch 1)\"", Ci),
                ("zsh -c \"gh run watch 1\"", Ci),
                ("cat <<EOF\nnotes\nEOF\ngh run watch 1", Ci),
                ("cmd ship watch-pr 5 \\\n  --greptile", Ci),
                // positions the old regex missed
                ("/opt/homebrew/bin/gh run watch 1", Ci),
                ("timeout -s KILL 600 gh run watch 1", Ci),
                ("{ gh run watch 1; }", Ci),
                ("bash -ec 'gh run watch 1'", Ci),
                ("x=1; until gh pr checks 5; do sleep 30; done", Ci),
                ("/usr/bin/timeout 60 gh run watch 1", Ci),
                ("env GH_TOKEN=x gh run watch 1", Ci),
                ("env -u GH_TOKEN gh run watch 1", Ci),
                ("nohup gh run watch 1 &", Ci),
                // a homebased submission covers only itself
                ("homebased task run -- x && gh run watch 1", Ci),
                ("homebased task run -- true; gh run watch 1", Ci),
                // a `<<` terminator must be the whole line, so the wait is body text
                ("cat <<EOF\nbody\n EOF\ngh run watch 1\nEOF", Allow),
                // `<<-` strips leading tabs from the terminator
                ("cat <<-EOF\n\tbody\n\tEOF\ngh run watch 1", Ci),
            ],
            false,
        );
    }

    #[test]
    fn mentions_and_opt_ins_are_allowed() {
        use Want::Allow;

        check(
            &[
                (
                    "homebased --json task run --name x --timeout 12h -- cmd ship watch-pr 5",
                    Allow,
                ),
                ("homebased task submit --name x -- gh run watch 1", Allow),
                ("grep -rn \"cmd ship watch-pr\" .", Allow),
                ("echo 'cmd ship watch-pr 5' > notes.txt", Allow),
                (
                    "git commit -m \"Port watch scripts to cmd ship watch-pr\"",
                    Allow,
                ),
                ("FOO=bar cargo test ship", Allow),
                ("git rm a/watch_pr.sh b/watch_run.sh", Allow),
                ("gh pr checks 5", Allow),
                ("gh run view 123 --log-failed", Allow),
                ("sleep 5 && cargo test", Allow),
                ("cmd ship plan", Allow),
                ("cmd sh --help", Allow),
                ("cmd ship watch-pr --help", Allow),
                ("cmd fl dfu", Allow),
                // a sleep around a `gh` call that does not read CI, from real
                // calls the old rule denied
                ("sleep 100; date; gh api rate_limit --jq .resources.core", Allow),
                (
                    "for i in 1 2 3 4 5 6; do s=$(gh pr view 962 --json state -q .state); [ \"$s\" = MERGED ] && break; sleep 5; done",
                    Allow,
                ),
                (
                    "for i in 1 2 3; do if git push -u origin x; then break; else sleep 15; fi; done; gh pr create --draft",
                    Allow,
                ),
                (
                    "cat <<'EOF' > notes.md\ngh run watch 1\nsleep 30\nEOF",
                    Allow,
                ),
                ("cat <<-EOF > notes.md\n\tgh run watch 1\n\tEOF", Allow),
                (
                    "git commit -F - <<EOF\nWait with sleep 30 and gh pr checks\nEOF",
                    Allow,
                ),
                ("git log --grep \"gh run watch\"", Allow),
                ("gh pr checks 5 | grep -- --watch", Allow),
                ("echo ok # gh run watch 1", Allow),
                ("rg 'sleep 30' && gh pr view 5", Allow),
                ("cat <<<\"gh run watch 1\"", Allow),
                ("bash scripts/release.sh", Allow),
                ("echo 'x' | bash -c 'echo gh run watch'", Allow),
                // false positives of the old regex
                ("git add watch.sh sleep.txt && gh pr view 5", Allow),
                ("git add a.sh sleep && gh pr view 5", Allow),
                ("git commit -m \"then gh run watch is gone\"", Allow),
                ("git commit -m \"timeout 5 gh run watch\"", Allow),
                ("echo \"do sleep 1\"; gh pr view 5", Allow),
                ("printf '%s\\n' \"a; sleep 5\" && gh pr view 5", Allow),
                // a wait on another machine does not hold this turn's shell
                ("ssh host gh run watch 1", Allow),
            ],
            false,
        );
    }

    #[test]
    fn pattern_kills_are_denied() {
        use Want::Kill;

        check(
            &[
                // the incident: a pgrep -f loop that also matched its own shell
                (
                    "for p in $(pgrep -f 'tail --pid=328742'); do kill $p; done",
                    Kill,
                ),
                ("pkill -f 'tail --pid=1'", Kill),
                ("pkill --full worker", Kill),
                ("pkill -9f worker", Kill),
                ("pkill -f9 worker", Kill),
                ("pkill -u praveen -f worker", Kill),
                ("/usr/bin/pkill -f worker", Kill),
                ("killall node", Kill),
                ("killall -9 python3", Kill),
                ("kill $(pgrep worker)", Kill),
                ("kill -9 `pidof worker`", Kill),
                ("kill \"$(cat worker.pid)\"", Kill),
                ("kill $(lsof -t -i:3000)", Kill),
                ("pgrep -f worker | xargs kill", Kill),
                ("pgrep worker | xargs -r kill -9", Kill),
                ("ps aux | grep worker | awk '{print $2}' | xargs kill", Kill),
                ("lsof -ti:3000 | xargs /bin/kill", Kill),
                ("pid=$(pgrep -f worker); kill \"$pid\"", Kill),
                (
                    "pid=$(ps -eo pid,args | awk '/worker/{print $1}'); kill $pid",
                    Kill,
                ),
                ("pgrep -f worker && pkill worker", Kill),
                // any pkill, since a name or parent match reaches session
                // processes too
                ("pkill worker", Kill),
                ("pkill node", Kill),
                ("pkill -x bash", Kill),
                ("pkill -P 4321", Kill),
                ("pkill -9 -P 4321", Kill),
                ("pkill -u praveen", Kill),
                ("pgrep worker | xargs pkill -P", Kill),
                ("while read p; do kill $p; done < <(pgrep worker)", Kill),
                ("kill 1", Kill),
                ("kill -9 1", Kill),
                ("kill 0", Kill),
                ("kill -9 -1", Kill),
                ("kill -s KILL -1", Kill),
                ("kill -- -1", Kill),
                ("kill -TERM -- -4321", Kill),
                ("kill -9 -$pgid", Kill),
                ("kill 4321 1", Kill),
                ("pkill systemd", Kill),
                ("pkill -x systemd-logind", Kill),
                ("kill systemd", Kill),
                ("sudo kill -9 1", Kill),
                ("sudo -n pkill -f worker", Kill),
                ("bash -c 'pkill -f worker'", Kill),
                ("timeout 5 killall worker", Kill),
                ("cd x && killall worker", Kill),
                ("cat <<EOF\nnotes\nEOF\npkill -f worker", Kill),
                // a homebased task runs its command on this machine all the same
                ("homebased task run -- pkill -f worker", Kill),
                (
                    "homebased --json task run --name x -- sh -lc 'pgrep -f w | xargs kill'",
                    Kill,
                ),
                (
                    "homebased task run --machine worker-host -- killall python",
                    Kill,
                ),
                // ssh runs the words after the destination on the remote host
                ("ssh worker-host pkill -f worker", Kill),
                ("ssh host pkill -f worker", Kill),
                ("ssh worker-host 'pkill -f worker'", Kill),
                ("ssh worker-host pkill node", Kill),
                ("ssh worker-host 'pkill -P 4321'", Kill),
                ("ssh worker-host killall python", Kill),
                ("ssh worker-host 'pgrep -f w | xargs kill'", Kill),
                (
                    "ssh worker-host 'for p in $(pgrep -f w); do kill $p; done'",
                    Kill,
                ),
                ("ssh worker-host 'pid=$(pgrep w); kill \"$pid\"'", Kill),
                ("ssh worker-host kill 1", Kill),
                ("ssh worker-host \"sh -c 'pkill -f w'\"", Kill),
                // option values are neither the destination nor the command
                ("ssh -p 2222 worker-host pkill node", Kill),
                (
                    "ssh -p2222 -i ~/.ssh/id -o BatchMode=yes worker-host pkill node",
                    Kill,
                ),
                ("ssh -J jump -l praveen worker-host pkill node", Kill),
                ("ssh -vp 2222 worker-host killall node", Kill),
                ("ssh -t -F cfg worker-host 'kill -9 -1'", Kill),
                ("ssh worker-host -l praveen -p 2222 pkill node", Kill),
                ("ssh -- worker-host pkill node", Kill),
                ("timeout 30 ssh worker-host pkill node", Kill),
                ("echo $(ssh worker-host pkill node)", Kill),
                ("bash -c \"ssh worker-host 'pkill -f w'\"", Kill),
                (
                    "homebased task run -- ssh worker-host pkill -f worker",
                    Kill,
                ),
                // a pid looked up over ssh is unchecked too
                (
                    "for p in $(ssh worker-host pgrep -f w); do ssh worker-host kill $p; done",
                    Kill,
                ),
                (
                    "for p in $(ssh worker-host pgrep -f w); do kill $p; done",
                    Kill,
                ),
                (
                    "pid=$(ssh worker-host pgrep w); ssh worker-host kill \"$pid\"",
                    Kill,
                ),
                // a heredoc a shell or ssh reads its commands from runs
                (
                    "ssh worker-host bash -s <<'EOF'\npkill -f worker\nEOF",
                    Kill,
                ),
                ("ssh worker-host <<'EOF'\npkill -f worker\nEOF", Kill),
                ("ssh worker-host 'bash -s' <<EOF\nkillall node\nEOF", Kill),
                ("bash <<'EOF'\npkill -f worker\nEOF", Kill),
                ("bash -s arg <<'EOF'\npkill -f worker\nEOF", Kill),
                ("sudo sh <<-EOF\n\tkill -9 1\n\tEOF", Kill),
                (
                    "cat <<'A'\nnotes\nA\nssh worker-host bash -s <<'B'\npgrep w | xargs kill\nB",
                    Kill,
                ),
                // wrappers that run the rest of the line
                ("nice -n 19 pkill -f worker", Kill),
                ("nice -19 killall node", Kill),
                ("ionice -c 3 nice pkill node", Kill),
                ("stdbuf -o L pkill node", Kill),
                ("setsid -f pkill node", Kill),
                ("command pkill -f worker", Kill),
                ("builtin kill $(pgrep worker)", Kill),
                ("doas -u root pkill node", Kill),
                ("sudo -R /srv kill 1", Kill),
                ("eval \"pkill -f worker\"", Kill),
                ("eval 'pid=$(pgrep w); kill $pid'", Kill),
                ("fuser -k 3000/tcp", Kill),
                ("fuser -km .", Kill),
                ("fuser --kill -n tcp 3000", Kill),
                ("bash <<< 'pkill -f worker'", Kill),
                ("bash <<EOF <<< 'pkill worker'\necho ok\nEOF", Kill),
                ("bash <<< 'echo ok' <<EOF\npkill worker\nEOF", Kill),
                ("ssh worker-host <<< 'pkill -f worker'", Kill),
                ("ssh worker-host bash -s <<< \"pkill -f worker\"", Kill),
                ("sudo -s <<'EOF'\npkill -f worker\nEOF", Kill),
                (
                    "ssh worker-host sudo -i <<'EOF'\npkill -f worker\nEOF",
                    Kill,
                ),
                ("sudo su - <<'EOF'\nkillall node\nEOF", Kill),
                ("su -c 'pkill -f worker' root", Kill),
                ("time -p pkill node", Kill),
            ],
            false,
        );
    }

    #[test]
    fn explicit_kills_and_mentions_are_allowed() {
        use Want::Allow;

        check(
            &[
                ("kill 4321", Allow),
                ("kill -9 4321 4322", Allow),
                ("kill -s TERM 4321", Allow),
                ("kill -0 4321", Allow),
                ("kill -- 4321", Allow),
                ("/bin/kill 4321", Allow),
                ("kill $!", Allow),
                ("sleep 100 & kill $!", Allow),
                ("kill %1", Allow),
                ("kill \"$pid\"", Allow),
                ("kill -TERM \"${pids[@]}\"", Allow),
                ("kill -l", Allow),
                ("kill -l 9", Allow),
                ("kill 4321; sleep 1; ps -p 4321", Allow),
                ("pgrep -f worker", Allow),
                ("pgrep -af 'cargo|rustc'", Allow),
                ("ps -eo pid,args | grep worker", Allow),
                ("ps aux", Allow),
                ("pidof worker", Allow),
                ("lsof -ti:3000", Allow),
                ("systemctl --user status", Allow),
                ("tmux kill-session -t x", Allow),
                ("docker kill web", Allow),
                ("grep -rn pkill .", Allow),
                ("rg 'killall|pkill -f' src", Allow),
                ("echo 'kill $(pgrep x)'", Allow),
                ("git commit -m \"Deny pkill -f and killall\"", Allow),
                ("git log --grep \"kill -9 1\"", Allow),
                (
                    "cat <<'EOF' > notes.md\npgrep -f x | xargs kill\nkillall node\nkill 1\nEOF",
                    Allow,
                ),
                (
                    "git commit -F - <<EOF\nStop using pkill -f and kill $(pgrep x)\nEOF",
                    Allow,
                ),
                ("echo ok # pkill -f worker", Allow),
                ("homebased task submit --name x -- kill 4321", Allow),
                ("homebased task run -- grep -rn 'pkill -f' .", Allow),
                ("ssh worker-host 'ps -eo pid,args'", Allow),
                ("ssh -p 2222 worker-host kill 4321", Allow),
                ("ssh worker-host 'kill -9 4321 4322'", Allow),
                ("ssh worker-host 'pgrep -af worker'", Allow),
                ("ssh worker-host 'grep -rn pkill .'", Allow),
                ("ssh worker-host echo 'pkill -f worker'", Allow),
                ("ssh worker-host 'tmux kill-session -t x'", Allow),
                ("ssh worker-host", Allow),
                ("ssh -N -L 3000:localhost:3000 worker-host", Allow),
                ("ssh-keygen -R worker-host", Allow),
                ("rsync -e 'ssh -p 2222' a worker-host:pkill.log", Allow),
                ("git commit -m \"Deny ssh worker-host pkill -f\"", Allow),
                (
                    "ssh worker-host bash -s <<'EOF'\nps -eo pid,args\nkill 4321\nEOF",
                    Allow,
                ),
                (
                    "ssh worker-host 'cat > notes.md' <<'EOF'\npkill -f worker\nEOF",
                    Allow,
                ),
                ("bash scripts/x.sh <<'EOF'\npkill -f worker\nEOF", Allow),
                ("bash -c 'cat' <<'EOF'\npkill -f worker\nEOF", Allow),
                ("nice -n 19 cargo test", Allow),
                ("command -v pkill", Allow),
                ("eval \"$(ssh-agent -s)\"", Allow),
                ("fuser 3000/tcp", Allow),
                ("fuser -v -n tcp 3000", Allow),
                ("cat <<< 'pkill -f worker'", Allow),
                ("<<EOF; bash\npkill worker\nEOF", Allow),
                ("git commit -F - <<< 'Subject\n\npkill worker'", Allow),
                ("grep -c pkill <<< \"$notes\"", Allow),
                ("sudo -u root tee x <<'EOF'\npkill -f worker\nEOF", Allow),
            ],
            false,
        );
    }

    #[test]
    fn commit_subjects_need_a_blank_line() {
        use Want::{Allow, Subject};

        check(
            &[
                // the call behind lookout-hub's bdd7dac
                (
                    "cd /home/praveen/code/lookout-hub && git add web/videos.html tests/hub.rs && git commit -q -F - <<'EOF'\nStop the explainers page from showing \"null\"\nThe last video in a list has no next video, and the action row put\nthat missing link straight into the DOM.\nEOF\ngit log -1 --oneline && git push 2>&1 | tail -2",
                    Subject,
                ),
                (
                    "git commit -q -F - <<'EOF'\nStop the explainers page from showing \"null\"\n\nThe last video in a list has no next video.\nEOF\ngit push",
                    Allow,
                ),
                ("git commit -m \"Subject\nBody\"", Subject),
                ("git commit -F - <<< 'Subject\npkill worker'", Subject),
                ("git commit -m \"Subject\n\nBody\"", Allow),
                ("git commit -m Subject -m \"Body\nmore\"", Allow),
                ("git -C repo commit -qam 'Subject\nBody'", Subject),
                ("git commit --amend -F - <<-EOF\n\tSubject\n\tBody\n\tEOF", Subject),
                ("git commit -m 'Subject only'", Allow),
                ("git commit --amend --no-edit", Allow),
                // text that only names a commit
                ("cat <<'EOF' > notes.md\ngit commit -m \"a\nb\"\nEOF", Allow),
                ("python3 - <<'EOF'\nCommit the files\nthen push\nEOF", Allow),
            ],
            false,
        );
    }

    #[test]
    fn background_bash_is_only_for_homebased_wait() {
        use Want::{Allow, Background, Both};

        check(
            &[
                ("cargo build --release", Background),
                ("homebased wait --next abc123", Allow),
                ("  homebased   wait --next a b", Allow),
                ("cd x\nhomebased wait --next a", Allow),
                ("npm run dev # long-lived: dev server", Background),
                ("pnpm dev", Background),
                // only a line that starts with the wait counts
                ("cd x && homebased wait --next a", Background),
                ("homebased wait", Background),
                ("gh run watch 1", Both),
                (
                    "homebased --json task run -- cmd ship watch-pr 5",
                    Background,
                ),
            ],
            true,
        );

        check(&[("cargo build --release", Allow)], false);

        // only a JSON `true` runs in the background, as with jq before
        let host = Fixture::new(true);
        let stdin = pre(
            "Bash",
            json!({"command": "cargo build", "run_in_background": "true"}),
        );
        assert_eq!(decision(Event::PreToolUse, &stdin, &host), Decision::Allow);
    }

    #[test]
    fn background_homebased_wait_leaves_its_limit_to_homebased() {
        let host = Fixture::new(true);
        let max = recommend::WAIT_TIMEOUT_MS;
        let too_short = Decision::Deny(wait_timeout_reason());

        let rows = [
            (
                json!({"command": "homebased wait --next a", "run_in_background": true, "timeout": max}),
                Decision::Allow,
            ),
            (
                json!({"command": "homebased wait --next --long a b", "run_in_background": true, "timeout": max}),
                Decision::Allow,
            ),
            (
                json!({"command": "homebased wait --next a", "run_in_background": true, "timeout": "7200000"}),
                Decision::Allow,
            ),
            (
                json!({"command": "homebased wait --next a", "run_in_background": true, "timeout": 3_300_000}),
                too_short.clone(),
            ),
            // Claude Code's 30-minute default would kill the wait first
            (
                json!({"command": "homebased wait --next a", "run_in_background": true}),
                too_short,
            ),
            // a foreground call is capped at 10 minutes by Claude Code itself
            (
                json!({"command": "homebased wait --next a", "timeout": 600_000}),
                Decision::Allow,
            ),
        ];

        for (input, expected) in rows {
            let stdin = pre("Bash", input.clone());
            assert_eq!(
                decision(Event::PreToolUse, &stdin, &host),
                expected,
                "{input}"
            );
        }
    }

    #[test]
    fn background_homebased_wait_is_registered_in_t3() {
        let post = |command: &str, response: serde_json::Value| {
            json!({
                "hook_event_name": "PostToolUse",
                "tool_name": "Bash",
                "tool_input": {"command": command, "run_in_background": true},
                "tool_response": response,
            })
            .to_string()
        };
        let reminder = |id: &str| {
            Decision::Context(format!(
                "Call `t3_background_wait` with taskIds [\"{id}\"] now, before ending the turn, so T3 lists the thread under Waiting."
            ))
        };

        let t3 = Fixture::new(true);
        let plain = Fixture::new(false);
        let id =
            json!({"stdout": "", "stderr": "", "interrupted": false, "backgroundTaskId": "bx1"});

        let rows = [
            (
                &t3,
                post("homebased wait --next a", id.clone()),
                reminder("bx1"),
            ),
            (
                &t3,
                post("cd x && homebased wait --next a", id.clone()),
                reminder("bx1"),
            ),
            (
                &t3,
                post("homebased wait --next a", json!({"stdout": "done"})),
                Decision::Allow,
            ),
            (
                &t3,
                post("homebased wait --next a", json!({"backgroundTaskId": ""})),
                Decision::Allow,
            ),
            (
                &t3,
                post("homebased wait --next a", json!("text")),
                Decision::Allow,
            ),
            (&t3, post("cargo build", id.clone()), Decision::Allow),
            (
                &plain,
                post("homebased wait --next a", id.clone()),
                Decision::Allow,
            ),
            (
                &t3,
                post(
                    "homebased wait --next a",
                    json!({"backgroundTaskId": "a\"b"}),
                ),
                reminder("a\\\"b"),
            ),
        ];

        for (host, stdin, expected) in rows {
            assert_eq!(
                decision(Event::PostToolUse, &stdin, host),
                expected,
                "{stdin}"
            );
        }
    }
}
