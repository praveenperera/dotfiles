use clap::{Parser, Subcommand};
use eyre::{eyre, Result, WrapErr};
use serde_json::{json, Value};
use std::io::{IsTerminal as _, Write as _};
use std::process::{Command, Stdio};
use xshell::{cmd, Shell};

use crate::{cmd::update, dotfiles_dir, fsutil, util::has_tool};

const HOST: &str = "praveen@ai5090";
/// Checks out the Homebased skill at the installed Homebased release
const HOMEBASED_SKILL_SYNC: &str = "bin/homebased-skill-sync";
const UPDATE_COMMAND: &str = "/home/praveen/.local/bin/fleet-update";
/// Pulls dotfiles on ai5090 and its code container
const DFU_COMMAND: &str = "/home/praveen/.local/bin/dfu";
/// The Mac mini, over Tailscale, which `dfu` pulls through ssh
const MINI_HOST: &str = "praveen@main";
/// The Mac mini's Homebased Fleet name
const MINI_FLEET_NAME: &str = "main";
/// Bare-metal RTX 5090 host `forge`, over LAN SSH (Tailscale SSH from `code` is blocked)
const FORGE_HOST: &str = "praveen@192.168.1.30";
/// `forge`'s Homebased Fleet name
const FORGE_FLEET_NAME: &str = "forge";
/// System `hostctl` binary installed on bare-metal hosts such as `forge`
const HOSTCTL_BIN: &str = "/usr/local/sbin/hostctl";
/// Pulls dotfiles on the Mac mini; `~` expands in its remote shell
const MINI_PULL: &str = "GIT_TERMINAL_PROMPT=0 git -C ~/code/dotfiles up";
/// Pulls dotfiles on `forge` without relying on a linked `~/.gitconfig` `up` alias
const FORGE_PULL: &str = "GIT_TERMINAL_PROMPT=0 git -C ~/code/dotfiles pull --rebase --prune && \
    GIT_TERMINAL_PROMPT=0 git -C ~/code/dotfiles submodule update --init --recursive";
/// Where the update pane records fleet-update's exit code, since tmux exits 0
/// when its session ends, whatever the command in it returned
const STATUS_DIR: &str = "/home/praveen/.local/state/fleet-update";

/// Updates gpu-ab, which has no self-update, through the install.sh its release
/// ships; that script checks the archive against the release checksum
const GPU_AB_UPDATE: &str = "set -o pipefail; \
    gh release download --repo praveenperera/gpu-ab --pattern install.sh -O - | bash";

/// Terminal type for ssh and tmux when the caller has no usable one
const FALLBACK_TERM: &str = "xterm-256color";

/// Machines that `fleet update` reaches through a queued Homebased task instead
/// of ssh in safe mode; Homebased sends it once the machine answers, so the mba,
/// which is often asleep, runs it when it wakes while main and forge run at once
const QUEUED_SAFE_MACHINES: &[&str] = &["mba", "main", "forge"];

/// Machines that still use a queued Homebased task under `--all`; `forge` runs
/// `hostctl update --all` interactively over ssh instead so `sudo` works
const QUEUED_FULL_MACHINES: &[&str] = &["mba", "main"];

/// Homebased coalesce key, so the updates a sleeping machine missed run once
const UPDATE_COALESCE_KEY: &str = "fleet-update";

/// The homelab checkout, relative to the home directory
const HOMELAB_CHECKOUT: &str = "code/homelab";
/// Deploys the homelab files the Fleet runs, such as the T3 path proxy, from
/// the pushed homelab commit; relative to the checkout
const HOMELAB_SYNC: &str = "scripts/fleet-sync";

#[derive(Debug, Clone, Parser)]
pub struct Fleet {
    #[command(subcommand)]
    pub subcommand: FleetCmd,
}

#[derive(Debug, Clone, Subcommand)]
pub enum FleetCmd {
    /// Pull ~/code/dotfiles with git up on ai5090, code, forge, and the Mac
    /// mini (main), through ssh from any other machine
    ///
    /// A failed pull on one does not stop the others; it exits non-zero
    /// when any of them failed
    #[command(name = "dotfiles-up", visible_alias = "dfu")]
    DotfilesUp,

    /// Pull ~/code/dotfiles, then update Codex, Claude Code, Grok Build, and
    /// installed cmd, cln, Homebased, codemode-mcp, and gpu-ab on ai5090, code,
    /// and forge; update cmd and any installed cln, aps, Homebased,
    /// codemode-mcp, and gpu-ab on the calling machine too if it was not
    /// updated remotely. Each Homebased update also checks out the Homebased
    /// skill at the matching release tag, and codemode-mcp and gpu-ab install
    /// their latest release binaries
    ///
    /// It also deploys the homelab files each machine runs, as pushed to
    /// homelab's origin/master, through ~/code/homelab/scripts/fleet-sync
    /// after pulling that checkout:
    /// ai5090's fleet-update, install-user-tools, and dotfiles-up, and the T3
    /// path proxy on ai5090, code, the Mac mini, and the mba, each only when
    /// it changed
    ///
    /// The Mac mini (main), the mba, and (in safe mode) forge get their update
    /// as a queued Homebased task that runs `fleet update --local` there; on
    /// bare-metal `hostctl` hosts such as forge, `--local` delegates to
    /// `hostctl update` plus `homebased-skill-sync`. Under `--all`, forge runs
    /// `hostctl update --all` interactively over LAN ssh so sudo works for APT
    /// upgrades and T3 Code. The mini and forge run at once; the mba, which is
    /// often asleep, runs it once someone has used it for two minutes, and
    /// queued updates it missed collapse to one
    ///
    /// Run on a machine other than ai5090 and code, such as the mini, it also
    /// pulls that machine's ~/code/dotfiles before updating its tools
    ///
    /// Without --all, this uses no sudo and changes no system packages;
    /// running Homebased daemons restart after their update
    ///
    /// On a Mac whose login keychain is locked, as it is over ssh, this first
    /// asks for its password so gh can read the private cln and aps releases
    ///
    /// It exits non-zero when fleet-update fails on ai5090 or its tmux session
    /// is detached before it ends, after still updating this machine. A cmd
    /// release whose build for this machine has not published yet only warns
    #[command(visible_alias = "up")]
    Update {
        /// Also upgrade APT packages and update T3 Code; this can use sudo and
        /// restart T3 Code
        #[arg(long)]
        all: bool,

        /// Update only this machine: pull ~/code/dotfiles, then update cmd and
        /// any installed cln, aps, Homebased and its skill, codemode-mcp, and
        /// gpu-ab, and on a Mac its homelab files; a failed step does not stop
        /// the rest
        #[arg(long, conflicts_with = "all")]
        local: bool,
    },
}

/// Selects how much of the fleet `fleet-update` is allowed to change
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpdateMode {
    /// User-owned tools only: no sudo, APT, or T3 Code
    Safe,
    /// Safe mode plus APT packages, T3 Code, sudo, and service restarts
    Full,
}

impl UpdateMode {
    fn from_all_flag(all: bool) -> Self {
        if all {
            Self::Full
        } else {
            Self::Safe
        }
    }

    /// Arguments for the installed `fleet-update` command on ai5090
    fn args(self) -> &'static [&'static str] {
        match self {
            Self::Safe => &[],
            Self::Full => &["--all"],
        }
    }

    // separate sessions keep `--all` from silently reattaching to a safe run;
    // fleet-update holds a lock so the two modes cannot run at the same time
    fn tmux_session(self) -> &'static str {
        match self {
            Self::Safe => "fleet-update",
            Self::Full => "fleet-update-all",
        }
    }

    /// The file the update pane writes fleet-update's exit code to
    fn status_path(self) -> String {
        format!("{STATUS_DIR}/{}.status", self.tmux_session())
    }
}

pub fn run_with_flags(sh: &Shell, flags: Fleet) -> Result<()> {
    match flags.subcommand {
        FleetCmd::DotfilesUp => run_dfu(sh),
        FleetCmd::Update { local: true, .. } => run_local_update(sh),
        FleetCmd::Update { all, .. } => run_update(sh, UpdateMode::from_all_flag(all)),
    }
}

fn run_dfu(sh: &Shell) -> Result<()> {
    let mut failures = Vec::new();

    // called by path because a non-interactive ssh shell has no ~/.local/bin on PATH
    step(&mut failures, "ai5090 and code", || {
        if on_ai5090(sh) {
            sh.cmd(DFU_COMMAND).run()?;
        } else {
            cmd!(sh, "ssh -o BatchMode=yes {HOST} {DFU_COMMAND}").run()?;
        }

        Ok(())
    });

    if local_fleet_name().as_deref() == Some(MINI_FLEET_NAME) {
        pull_dotfiles(&mut failures);
    } else {
        // the timeout keeps an unreachable mini from stalling a deploy step
        step(&mut failures, "main", || {
            eprintln!("\nUpdating main");
            cmd!(
                sh,
                "ssh -o BatchMode=yes -o ConnectTimeout=10 {MINI_HOST} {MINI_PULL}"
            )
            .run()?;
            Ok(())
        });
    }

    if on_forge(sh) {
        pull_dotfiles(&mut failures);
    } else {
        step(&mut failures, "forge", || {
            eprintln!("\nUpdating forge");
            cmd!(
                sh,
                "ssh -o BatchMode=yes -o ConnectTimeout=10 {FORGE_HOST} {FORGE_PULL}"
            )
            .run()?;
            Ok(())
        });
    }

    finish(failures)
}

/// Pull this machine's ~/code/dotfiles, recording a failure as `dotfiles`
fn pull_dotfiles(failures: &mut Vec<String>) {
    step(failures, "dotfiles", || {
        let dotfiles = dotfiles_dir()?;
        let dotfiles = dotfiles
            .to_str()
            .ok_or_else(|| eyre!("non-UTF-8 path {}", dotfiles.display()))?;
        let has_alias = Command::new("git")
            .args(["config", "--get", "alias.up"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success());
        if has_alias {
            run_attached("git", &["-C", dotfiles, "up"])
        } else {
            run_attached("git", &["-C", dotfiles, "pull", "--rebase", "--prune"])?;
            run_attached(
                "git",
                &[
                    "-C",
                    dotfiles,
                    "submodule",
                    "update",
                    "--init",
                    "--recursive",
                ],
            )
        }
    });
}

fn run_update(sh: &Shell, mode: UpdateMode) -> Result<()> {
    // asks before the long remote update, so the run needs nobody afterwards
    unlock_keychain_for_gh(sh);

    // queued first, so a remote failure below cannot skip a queued machine
    queue_machine_updates(sh, mode);

    let local = on_ai5090(sh);
    require_update_command(local)?;

    clear_stale_session(local, mode.tmux_session())?;

    // the remote run and this machine's tools are independent, so a failed
    // remote run is reported at the end instead of skipping the rest
    let mut failures = Vec::new();

    // first, so the run below uses the pushed fleet-update and installer;
    // ai5090 has no homelab checkout to sync from
    if !local {
        sync_homelab(&mut failures, "ai5090", "homelab files on ai5090 and code");
    }

    step(&mut failures, "ai5090 and code", || {
        ai5090_shell(local, &format!("rm -f {}", mode.status_path()))
            .status()
            .wrap_err("failed to clear the last fleet-update result")?;

        let (program, args) = update_argv(local, mode);
        let args = args.iter().map(String::as_str).collect::<Vec<_>>();
        run_attached(program, &args)?;
        remote_result(local, mode)
    });

    if mode == UpdateMode::Full && !on_forge(sh) {
        step(&mut failures, "forge", || {
            let (program, args) = forge_full_update_argv();
            let args = args.iter().map(String::as_str).collect::<Vec<_>>();
            run_attached(program, &args)
        });
    }

    // fleet-update pulls ai5090 and code, and a queued update pulls the
    // machine it runs on, but this machine is neither when it is the mini,
    // the mba, or forge
    if !updated_by_remote_script(sh) {
        if has_hostctl() {
            run_hostctl_update(sh, mode, &mut failures);
        } else {
            pull_dotfiles(&mut failures);
            update_tools(sh, &mut failures);
        }
    }

    finish(failures)
}

/// The exit code the update pane recorded, as a result
///
/// A missing record means the run has not ended, as when its tmux session was
/// detached, so its result is not known yet
fn remote_result(on_ai5090: bool, mode: UpdateMode) -> Result<()> {
    let output = ai5090_shell(on_ai5090, &format!("cat {}", mode.status_path()))
        .stderr(Stdio::null())
        .output()
        .wrap_err("failed to read the fleet-update result")?;

    let recorded = String::from_utf8_lossy(&output.stdout);
    match recorded.trim().parse::<i32>() {
        Ok(0) => Ok(()),
        Ok(code) => Err(eyre!(
            "fleet-update exited with code {code}; its output is above"
        )),
        Err(_) => Err(eyre!(
            "fleet-update has not finished, so its result is unknown; reattach with \
             `ssh -t {HOST} tmux attach -t ={}`",
            mode.tmux_session()
        )),
    }
}

/// Update only this machine, as a queued update does on a machine that was asleep
fn run_local_update(sh: &Shell) -> Result<()> {
    unlock_keychain_for_gh(sh);

    let mut failures = Vec::new();
    if has_hostctl() {
        run_hostctl_update(sh, UpdateMode::Safe, &mut failures);
    } else {
        pull_dotfiles(&mut failures);
        update_tools(sh, &mut failures);
    }
    finish(failures)
}

/// Update a bare-metal `hostctl`-managed host (`forge`, `storm`) and sync the Homebased skill
fn run_hostctl_update(sh: &Shell, mode: UpdateMode, failures: &mut Vec<String>) {
    step(failures, "hostctl update", || {
        let mut args = vec!["update"];
        if mode == UpdateMode::Full {
            args.push("--all");
        }
        run_attached(HOSTCTL_BIN, &args)
    });

    if has_tool(sh, "homebased") {
        step(failures, "homebased skill", || {
            let sync = dotfiles_dir()?.join(HOMEBASED_SKILL_SYNC);
            let sync = sync
                .to_str()
                .ok_or_else(|| eyre!("non-UTF-8 path {}", sync.display()))?;
            run_attached(sync, &[])
        });
    }
}

fn has_hostctl() -> bool {
    std::path::Path::new(HOSTCTL_BIN).is_file()
}

/// Interactive ssh command that runs `hostctl update --all` on `forge`
fn forge_full_update_argv() -> (&'static str, Vec<String>) {
    let remote = format!(
        "{HOSTCTL_BIN} update --all && if command -v homebased >/dev/null 2>&1 && [ -x \"$HOME/code/dotfiles/{HOMEBASED_SKILL_SYNC}\" ]; then \"$HOME/code/dotfiles/{HOMEBASED_SKILL_SYNC}\"; fi"
    );
    (
        "ssh",
        vec![
            "-tt".to_owned(),
            "-o".to_owned(),
            "ConnectTimeout=10".to_owned(),
            FORGE_HOST.to_owned(),
            remote,
        ],
    )
}

/// Update cmd and any installed cln, aps, Homebased, codemode-mcp, and gpu-ab on this machine
///
/// Each step runs even when an earlier one failed, because they are
/// independent and an unattended run has nobody to rerun the rest
fn update_tools(sh: &Shell, failures: &mut Vec<String>) {
    if has_tool(sh, "cln") {
        step(failures, "cln", || run_attached("cln", &["update"]));
    }

    if has_tool(sh, "aps") {
        step(failures, "aps", || run_attached("aps", &["update"]));
    }

    if has_tool(sh, "homebased") {
        step(failures, "homebased", || {
            run_attached("homebased", &["update"])?;

            let sync = dotfiles_dir()?.join(HOMEBASED_SKILL_SYNC);
            let sync = sync
                .to_str()
                .ok_or_else(|| eyre!("non-UTF-8 path {}", sync.display()))?;
            run_attached(sync, &[])
        });
    }

    // on a Mac this installs the signed release and skips the restart when
    // already current; ai5090 and code build theirs in fleet-update instead
    if has_tool(sh, "codemode-mcp") {
        step(failures, "codemode-mcp", || {
            run_attached("codemode-mcp", &["update"])
        });
    }

    // only hosts that run GPU benches install gpu-ab, so update it only where it is present
    if has_tool(sh, "gpu-ab") {
        step(failures, "gpu-ab", || {
            run_attached("bash", &["-c", GPU_AB_UPDATE])
        });
    }

    if cfg!(target_os = "macos") {
        sync_homelab(failures, "mac", "homelab files");
    }

    // last, because a just-tagged release has no assets until its build
    // finishes; this also refreshes the btx and prc links to the new binary
    step(failures, "cmd", || {
        let updated = update::run_with_flags(
            sh,
            update::Update {
                force: false,
                wait: false,
            },
        );

        // `cmd release` installs this machine's build before CI tags it, so a
        // release whose build is still running is no reason to fail the update
        match updated {
            Err(error) if error.downcast_ref::<update::AssetPending>().is_some() => {
                eprintln!("warning: {error}; this machine keeps its current cmd");
                Ok(())
            }
            other => other,
        }
    });
}

/// Deploy the pushed homelab files for `target` through this machine's homelab checkout
///
/// A machine without the checkout skips it with a note, since the files can
/// only come from a checkout
fn sync_homelab(failures: &mut Vec<String>, target: &str, name: &str) {
    let checkout = match fsutil::home_dir() {
        Ok(home) => home.join(HOMELAB_CHECKOUT),
        Err(error) => {
            eprintln!("{name} update failed: {error:#}");
            failures.push(name.to_owned());
            return;
        }
    };

    if !checkout.join(".git").exists() {
        eprintln!(
            "no homelab checkout at {}, so {name} were not synced",
            checkout.display()
        );
        return;
    }

    step(failures, name, || {
        let checkout = checkout
            .to_str()
            .ok_or_else(|| eyre!("non-UTF-8 path {}", checkout.display()))?;

        // nothing else keeps a Mac's checkout current, and an old one may not
        // have the sync script yet; a pull blocked by local work still syncs,
        // since the script deploys the pushed commit rather than the checkout
        let pulled = Command::new("git")
            .args(["-C", checkout, "pull", "--ff-only", "--quiet"])
            .env("GIT_TERMINAL_PROMPT", "0")
            .status()
            .is_ok_and(|status| status.success());
        if !pulled {
            eprintln!("warning: could not pull {checkout}, so its current sync script runs");
        }

        let sync = format!("{checkout}/{HOMELAB_SYNC}");
        run_attached(&sync, &[target])
    });
}

/// Unlock the macOS login keychain when it is locked and someone can type its password
///
/// An ssh session cannot read the login keychain until it is unlocked, so gh
/// has no token there and the private cln and aps release lookups fail as
/// "release not found". A failed unlock only warns: those steps then fail on
/// their own and the rest still update
fn unlock_keychain_for_gh(sh: &Shell) {
    if !cfg!(target_os = "macos") || !std::io::stdin().is_terminal() {
        return;
    }

    if !has_tool(sh, "cln") && !has_tool(sh, "aps") {
        return;
    }

    let unlocked = Command::new("security")
        .arg("show-keychain-info")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success());

    if unlocked {
        return;
    }

    eprintln!("the login keychain is locked, so gh cannot read its token; unlock it to update cln and aps");
    if let Err(error) = run_attached("security", &["unlock-keychain"]) {
        eprintln!("warning: could not unlock the login keychain: {error:#}");
    }
}

/// Run one update step, recording its name when it fails
fn step(failures: &mut Vec<String>, name: &str, run: impl FnOnce() -> Result<()>) {
    if let Err(error) = run() {
        eprintln!("{name} update failed: {error:#}");
        failures.push(name.to_owned());
    }
}

fn finish(failures: Vec<String>) -> Result<()> {
    if failures.is_empty() {
        return Ok(());
    }

    Err(eyre!("update failed for {}", failures.join(", ")))
}

fn queued_machines(mode: UpdateMode) -> &'static [&'static str] {
    match mode {
        UpdateMode::Safe => QUEUED_SAFE_MACHINES,
        UpdateMode::Full => QUEUED_FULL_MACHINES,
    }
}

/// Queue `fleet update --local` on each queued machine other than this one
///
/// A failure here only warns: the rest of the fleet still updates
fn queue_machine_updates(sh: &Shell, mode: UpdateMode) {
    if !has_tool(sh, "homebased") {
        eprintln!("homebased is not installed, so no update is queued for mba, main, or forge");
        return;
    }

    let this_machine = local_fleet_name();
    for machine in queued_machines(mode) {
        if this_machine.as_deref() == Some(*machine) {
            continue;
        }

        match queue_update(machine) {
            Ok(queued) if queued.status == "held" => println!(
                "{machine} is asleep; its update waits as Homebased task {} and runs when it wakes",
                queued.id
            ),
            Ok(queued) => println!("{machine}: update started as Homebased task {}", queued.id),
            Err(error) => eprintln!("warning: could not queue the update for {machine}: {error:#}"),
        }
    }
}

/// Homebased answer to a queued update
struct QueuedUpdate {
    id: String,
    status: String,
}

/// Submit the update spec for `machine` through the local Homebased daemon
///
/// `--allow-other-thread` lets a Homebased worker, such as an agent running
/// this update, queue it too: the update belongs to no thread, not the worker's
fn queue_update(machine: &str) -> Result<QueuedUpdate> {
    let spec = update_spec(machine);
    let mut child = Command::new("homebased")
        .args([
            "--json",
            "task",
            "submit",
            "--spec",
            "-",
            "--allow-other-thread",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .wrap_err("failed to run `homebased task submit`")?;
    child
        .stdin
        .take()
        .ok_or_else(|| eyre!("homebased task submit has no stdin"))?
        .write_all(spec.to_string().as_bytes())
        .wrap_err("failed to send the update spec to homebased")?;
    let output = child
        .wait_with_output()
        .wrap_err("failed to wait for `homebased task submit`")?;

    if !output.status.success() {
        return Err(eyre!("{}", String::from_utf8_lossy(&output.stderr).trim()));
    }

    let body: Value = serde_json::from_slice(&output.stdout)
        .wrap_err("homebased task submit printed invalid JSON")?;
    let field = |name: &str| {
        body.get(name)
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| eyre!("homebased task submit printed no {name}"))
    };

    Ok(QueuedUpdate {
        id: field("id")?,
        status: field("status")?,
    })
}

/// Homebased spec that runs `cmd fleet update --local` on `machine`
///
/// It has no thread, so nothing wakes an agent when it ends. cmd updates
/// itself first, so a machine asleep through a cmd release still runs the
/// newest update steps. The executor's daemon PATH has ~/.local/bin, where
/// cmd lives
fn update_spec(machine: &str) -> Value {
    json!({
        "api_version": 1,
        // no session waits on it, so its ending wakes no agent hours later
        "thread": null,
        "name": "fleet update",
        "cwd": "~/",
        "machine": machine,
        "wait_for_machine": true,
        "coalesce": UPDATE_COALESCE_KEY,
        "timeout": "1h",
        "workload": {
            "type": "task",
            "command": ["/bin/sh", "-c", "cmd update; exec cmd fleet update --local"]
        }
    })
}

/// This machine's Homebased Fleet name, when Homebased answers
fn local_fleet_name() -> Option<String> {
    let output = Command::new("homebased")
        .args(["--json", "fleet", "machines"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let body: Value = serde_json::from_slice(&output.stdout).ok()?;
    body.get("local")?.get("name")?.as_str().map(str::to_owned)
}

fn require_update_command(on_ai5090: bool) -> Result<()> {
    let installed = if on_ai5090 {
        Command::new("test")
            .args(["-x", UPDATE_COMMAND])
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    } else {
        Command::new("ssh")
            .args(["-o", "BatchMode=yes", HOST, "test", "-x", UPDATE_COMMAND])
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    };

    if installed {
        return Ok(());
    }

    Err(eyre!(
        "fleet-update is not installed at {UPDATE_COMMAND}; setup-host.sh installs it"
    ))
}

/// Remove an update session whose panes are not running `fleet-update`
///
/// `new-session -A` attaches to any session with the name and ignores the
/// command, which is how an interrupted run is resumed. tmux-continuum
/// restores saved sessions after a reboot as plain shells, so a session saved
/// mid-update would otherwise swallow every later update without running it
fn clear_stale_session(on_ai5090: bool, session: &str) -> Result<()> {
    let target = format!("={session}");

    // `list-panes` takes a window target, which falls back to a prefix match
    // such as `fleet-update-all`, so check for the exact session first
    let exists = tmux_command(on_ai5090, &["has-session", "-t", &target])
        .stderr(Stdio::null())
        .status()
        .wrap_err("failed to run `tmux has-session`")?;

    // no such session, so `new-session` creates a fresh one
    if !exists.success() {
        return Ok(());
    }

    let panes = tmux_command(
        on_ai5090,
        &[
            "list-panes",
            "-s",
            "-t",
            &target,
            "-F",
            "#{pane_start_command}",
        ],
    )
    .stderr(Stdio::null())
    .output()
    .wrap_err("failed to run `tmux list-panes`")?;

    // no such session, so `new-session` creates a fresh one
    if !panes.status.success() {
        return Ok(());
    }

    if runs_update(&String::from_utf8_lossy(&panes.stdout)) {
        return Ok(());
    }

    eprintln!("tmux session {session} is not running {UPDATE_COMMAND}; replacing it");
    let status = tmux_command(on_ai5090, &["kill-session", "-t", &target])
        .status()
        .wrap_err("failed to run `tmux kill-session`")?;

    if status.success() {
        return Ok(());
    }

    Err(eyre!("could not remove stale tmux session {session}"))
}

/// Whether any pane in `start_commands`, one per line, was started as `fleet-update`
fn runs_update(start_commands: &str) -> bool {
    start_commands
        .lines()
        .any(|command| command.trim_start_matches('"').starts_with(UPDATE_COMMAND))
}

/// A non-interactive shell `script` on ai5090, through ssh when called elsewhere
fn ai5090_shell(on_ai5090: bool, script: &str) -> Command {
    let mut command = if on_ai5090 {
        let mut command = Command::new("sh");
        command.arg("-c");
        command
    } else {
        let mut command = Command::new("ssh");
        command.args(["-o", "BatchMode=yes", HOST]);
        command
    };

    command.arg(script);
    command
}

/// A non-interactive tmux invocation on ai5090, through ssh when called elsewhere
fn tmux_command(on_ai5090: bool, args: &[&str]) -> Command {
    if on_ai5090 {
        let mut command = Command::new("tmux");
        command.args(args);
        return command;
    }

    // ssh joins its arguments into one line for the remote zsh, which would
    // expand `=name` into a command path and `#` into a comment
    let mut command = Command::new("ssh");
    command
        .args(["-o", "BatchMode=yes", HOST, "tmux"])
        .args(args.iter().map(|arg| shell_quote(arg)));
    command
}

fn shell_quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', "'\\''"))
}

/// The command the update pane runs: fleet-update, then a record of its exit
/// code for `remote_result`. It starts with fleet-update, which is what
/// `runs_update` looks for when it decides whether to reuse a session
fn pane_command(mode: UpdateMode) -> String {
    let command = std::iter::once(UPDATE_COMMAND)
        .chain(mode.args().iter().copied())
        .collect::<Vec<_>>()
        .join(" ");

    format!(
        "{command}; code=$?; mkdir -p {STATUS_DIR} && echo $code > {}; exit $code",
        mode.status_path()
    )
}

fn update_argv(on_ai5090: bool, mode: UpdateMode) -> (&'static str, Vec<String>) {
    let session = mode.tmux_session();

    if on_ai5090 {
        let args = ["new-session", "-A", "-s", session]
            .map(str::to_owned)
            .into_iter()
            .chain([pane_command(mode)])
            .collect();

        return ("tmux", args);
    }

    // force a remote pty even when stdin is not a local tty; ssh joins its
    // arguments into one line for the remote shell, so the pane command is
    // quoted to reach tmux as one argument
    let args = ["-tt", HOST, "tmux", "new-session", "-A", "-s", session]
        .map(str::to_owned)
        .into_iter()
        .chain([shell_quote(&pane_command(mode))])
        .collect();

    ("ssh", args)
}

fn run_attached(program: &str, args: &[&str]) -> Result<()> {
    // inherit stdin so ssh and tmux can use the local tty; xshell run() uses
    // /dev/null and then ssh -t refuses to allocate a pty
    eprintln!("$ {program} {}", args.join(" "));

    let mut command = Command::new(program);
    // ssh passes TERM to the remote pty, and tmux refuses to start when it
    // is unset or dumb, as it is under agents and other non-interactive shells
    if let Some(term) = fallback_term(std::env::var("TERM").ok().as_deref()) {
        command.env("TERM", term);
    }

    let status = command
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .wrap_err_with(|| format!("failed to run `{program}`"))?;

    if status.success() {
        return Ok(());
    }

    let displayed = std::iter::once(program)
        .chain(args.iter().copied())
        .collect::<Vec<_>>()
        .join(" ");
    let code = status.code().unwrap_or(1);

    Err(eyre!(
        "command exited with non-zero code `{displayed}`: {code}"
    ))
}

/// Terminal type to set when `current` cannot drive tmux
fn fallback_term(current: Option<&str>) -> Option<&'static str> {
    match current.map(str::trim) {
        None | Some("" | "dumb") => Some(FALLBACK_TERM),
        Some(_) => None,
    }
}

fn on_ai5090(sh: &Shell) -> bool {
    cmd!(sh, "hostname -s")
        .read()
        .is_ok_and(|name| is_ai5090_host(&name))
}

fn on_forge(sh: &Shell) -> bool {
    local_fleet_name().as_deref() == Some(FORGE_FLEET_NAME)
        || cmd!(sh, "hostname -s")
            .read()
            .is_ok_and(|name| is_forge_host(&name))
}

fn updated_by_remote_script(sh: &Shell) -> bool {
    cmd!(sh, "hostname -s")
        .read()
        .is_ok_and(|name| is_remote_updated_host(&name))
}

fn is_ai5090_host(hostname: &str) -> bool {
    hostname.trim() == "ai5090"
}

fn is_forge_host(hostname: &str) -> bool {
    hostname.trim() == FORGE_FLEET_NAME
}

fn is_remote_updated_host(hostname: &str) -> bool {
    matches!(hostname.trim(), "ai5090" | "code")
}

#[cfg(test)]
mod tests {
    use super::{
        fallback_term, forge_full_update_argv, is_ai5090_host, is_forge_host,
        is_remote_updated_host, pane_command, queued_machines, runs_update, shell_quote,
        update_argv, UpdateMode, FALLBACK_TERM, FORGE_HOST, HOST, HOSTCTL_BIN, STATUS_DIR,
        UPDATE_COMMAND,
    };

    #[test]
    fn reuses_only_a_session_that_runs_fleet_update() {
        assert!(runs_update("/home/praveen/.local/bin/fleet-update\n"));
        assert!(runs_update(
            "\"/home/praveen/.local/bin/fleet-update\" --all\n"
        ));
        // tmux-continuum restores a saved session as a shell with no start command
        assert!(!runs_update("\n"));
        assert!(!runs_update("zsh\n"));
    }

    #[test]
    fn quotes_tmux_arguments_for_the_remote_shell() {
        assert_eq!(shell_quote("=fleet-update"), "'=fleet-update'");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
    }

    #[test]
    fn sets_a_terminal_type_only_when_tmux_cannot_use_the_current_one() {
        assert_eq!(fallback_term(None), Some(FALLBACK_TERM));
        assert_eq!(fallback_term(Some("")), Some(FALLBACK_TERM));
        assert_eq!(fallback_term(Some("dumb")), Some(FALLBACK_TERM));
        assert_eq!(fallback_term(Some("xterm-ghostty")), None);
    }

    #[test]
    fn treats_ai5090_as_local() {
        assert!(is_ai5090_host("ai5090"));
        assert!(is_ai5090_host("ai5090\n"));
    }

    #[test]
    fn treats_other_hosts_as_remote() {
        assert!(!is_ai5090_host("code"));
        assert!(!is_ai5090_host("workstation"));
    }

    #[test]
    fn local_homebased_update_skips_remote_machines() {
        assert!(is_remote_updated_host("ai5090"));
        assert!(is_remote_updated_host("code\n"));
        assert!(!is_remote_updated_host("workstation"));
    }

    #[test]
    fn safe_mode_passes_no_flags() {
        let mode = UpdateMode::from_all_flag(false);

        assert_eq!(mode, UpdateMode::Safe);
        assert!(mode.args().is_empty());
    }

    #[test]
    fn full_mode_passes_only_all_flag() {
        let mode = UpdateMode::from_all_flag(true);

        assert_eq!(mode, UpdateMode::Full);
        assert_eq!(mode.args(), ["--all"]);
    }

    #[test]
    fn pane_records_the_exit_code_and_keeps_its_session_reusable() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_str().unwrap();

        for (mode, code) in [(UpdateMode::Safe, 0), (UpdateMode::Full, 3)] {
            let command = pane_command(mode);
            assert!(runs_update(&command), "{command}");

            // the real script is swapped for one that exits with `code`
            let script = command
                .replace(
                    UPDATE_COMMAND,
                    &format!("exit_with() {{ return {code}; }}; exit_with"),
                )
                .replace(STATUS_DIR, state);
            let status = std::process::Command::new("sh")
                .args(["-c", &script])
                .status()
                .unwrap();
            let recorded =
                std::fs::read_to_string(format!("{state}/{}.status", mode.tmux_session())).unwrap();

            assert_eq!(status.code(), Some(code));
            assert_eq!(recorded.trim(), code.to_string());
        }
    }

    #[test]
    fn remote_update_forces_a_pty_and_passes_the_pane_command_as_one_word() {
        let (program, args) = update_argv(false, UpdateMode::Full);

        assert_eq!(program, "ssh");
        assert_eq!(
            args[..7],
            [
                "-tt",
                HOST,
                "tmux",
                "new-session",
                "-A",
                "-s",
                "fleet-update-all"
            ]
        );
        assert_eq!(args[7], shell_quote(&pane_command(UpdateMode::Full)));
        assert_eq!(args.len(), 8);
    }

    #[test]
    fn safe_mode_queues_forge_while_full_mode_runs_hostctl_over_ssh() {
        assert_eq!(queued_machines(UpdateMode::Safe), ["mba", "main", "forge"]);
        assert_eq!(queued_machines(UpdateMode::Full), ["mba", "main"]);
        assert!(is_forge_host("forge\n"));
        assert!(!is_forge_host("code"));

        let (program, args) = forge_full_update_argv();
        assert_eq!(program, "ssh");
        assert_eq!(args[..4], ["-tt", "-o", "ConnectTimeout=10", FORGE_HOST]);
        assert!(args[4].starts_with(&format!("{HOSTCTL_BIN} update --all")));
    }
}
