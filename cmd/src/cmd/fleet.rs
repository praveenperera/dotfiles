use clap::{Parser, Subcommand};
use eyre::{eyre, Result, WrapErr};
use serde_json::{json, Value};
use std::io::{IsTerminal as _, Write as _};
use std::process::{Command, Stdio};
use xshell::{cmd, Shell};

use crate::{cmd::update, dotfiles_dir, fsutil, util::has_tool};

/// Checks out the Homebased skill at the installed Homebased release
const HOMEBASED_SKILL_SYNC: &str = "bin/homebased-skill-sync";
/// The Mac mini, over Tailscale, which `dfu` pulls through ssh
const MINI_HOST: &str = "praveen@main";
/// The Mac mini's Homebased Fleet name
const MINI_FLEET_NAME: &str = "main";
/// Bare-metal host forge over LAN SSH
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
/// Updates gpu-ab, which has no self-update, through the install.sh its release
/// ships; that script checks the archive against the release checksum
const GPU_AB_UPDATE: &str = "set -o pipefail; \
    gh release download --repo praveenperera/gpu-ab --pattern install.sh -O - | bash";

/// Terminal type for ssh when the caller has no usable one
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
    /// Pull ~/code/dotfiles on forge and the Mac mini (main)
    ///
    /// A failed pull on one does not stop the others; it exits non-zero
    /// when any of them failed
    #[command(name = "dotfiles-up", visible_alias = "dfu")]
    DotfilesUp,

    /// Update this machine and queue updates on the other Fleet machines
    ///
    /// Homebased queues main, mba, and forge. A sleeping machine runs its
    /// latest pending update when it wakes. Each machine updates its tools
    /// and syncs the Homebased skill with its installed release.
    ///
    /// With --all, forge runs hostctl over interactive SSH or directly
    /// when called on forge. This lets sudo ask for a password.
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

/// Which updates to run on hostctl machines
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

    let mut failures = Vec::new();

    if mode == UpdateMode::Full && !on_forge(sh) {
        step(&mut failures, "forge", || {
            let (program, args) = forge_full_update_argv();
            let args = args.iter().map(String::as_str).collect::<Vec<_>>();
            run_attached(program, &args)
        });
    }

    update_this_machine(sh, mode, &mut failures);

    finish(failures)
}

/// Update only this machine, as a queued update does on a machine that was asleep
fn run_local_update(sh: &Shell) -> Result<()> {
    unlock_keychain_for_gh(sh);

    let mut failures = Vec::new();
    update_this_machine(sh, UpdateMode::Safe, &mut failures);
    finish(failures)
}

fn update_this_machine(sh: &Shell, mode: UpdateMode, failures: &mut Vec<String>) {
    if has_hostctl() {
        run_hostctl_update(sh, mode, failures);
    } else {
        pull_dotfiles(failures);
        update_tools(sh, failures);
    }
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

fn run_attached(program: &str, args: &[&str]) -> Result<()> {
    // inherit stdin so ssh can use the local tty; xshell run() uses
    // /dev/null and then ssh -t refuses to allocate a pty
    eprintln!("$ {program} {}", args.join(" "));

    let mut command = Command::new(program);
    // ssh passes TERM to the remote pty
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

/// Terminal type to set when `current` cannot drive an interactive shell
fn fallback_term(current: Option<&str>) -> Option<&'static str> {
    match current.map(str::trim) {
        None | Some("" | "dumb") => Some(FALLBACK_TERM),
        Some(_) => None,
    }
}

fn on_forge(sh: &Shell) -> bool {
    local_fleet_name().as_deref() == Some(FORGE_FLEET_NAME)
        || cmd!(sh, "hostname -s")
            .read()
            .is_ok_and(|name| is_forge_host(&name))
}

fn is_forge_host(hostname: &str) -> bool {
    hostname.trim() == FORGE_FLEET_NAME
}

#[cfg(test)]
mod tests {
    use super::{
        fallback_term, forge_full_update_argv, is_forge_host, queued_machines, UpdateMode,
        FALLBACK_TERM, FORGE_HOST, HOSTCTL_BIN,
    };

    #[test]
    fn sets_a_terminal_type_only_when_ssh_cannot_use_the_current_one() {
        assert_eq!(fallback_term(None), Some(FALLBACK_TERM));
        assert_eq!(fallback_term(Some("")), Some(FALLBACK_TERM));
        assert_eq!(fallback_term(Some("dumb")), Some(FALLBACK_TERM));
        assert_eq!(fallback_term(Some("xterm-ghostty")), None);
    }

    #[test]
    fn safe_mode_queues_forge_while_full_mode_runs_hostctl_over_ssh() {
        assert_eq!(
            queued_machines(UpdateMode::from_all_flag(false)),
            ["mba", "main", "forge"]
        );
        assert_eq!(
            queued_machines(UpdateMode::from_all_flag(true)),
            ["mba", "main"]
        );
        assert!(is_forge_host("forge\n"));
        assert!(!is_forge_host("code"));

        let (program, args) = forge_full_update_argv();
        assert_eq!(program, "ssh");
        assert_eq!(args[..4], ["-tt", "-o", "ConnectTimeout=10", FORGE_HOST]);
        assert!(args[4].starts_with(&format!("{HOSTCTL_BIN} update --all")));
    }
}
