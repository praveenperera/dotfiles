pub mod agent_target;
pub mod agy;
pub mod aws;
pub mod better_context;
pub mod billing;
pub mod bootstrap;
pub mod cache;
mod chat_history;
pub mod cloudflare;
pub mod codex;
pub mod crate_versions;
mod cursor;
pub mod file;
pub mod fleet;
pub mod gcloud;
pub mod gcp;
pub mod generate;
pub mod git;
pub mod hook;
pub mod install;
pub mod instructions;
pub mod main_cmd;
pub mod mcp;
pub mod modal;
pub mod pack;
pub mod port;
mod project_root;
pub mod secrets;
pub mod ship;
pub mod skill;
pub mod statusline;
pub mod sync;
pub mod t3;
pub mod terraform;
pub mod tmux;
pub mod update;
pub mod usage;
pub mod vault;

use clap::Parser;
use eyre::Result;
use log::debug;
use xshell::Shell;

use main_cmd::{Cmd, MainCmd};
use std::ffi::OsString;

/// Runs the commands that need no shell, or returns `None` for every other
/// command. The status line and hooks read their paths from stdin and must
/// answer from a deleted directory, such as a removed worktree, where
/// `Shell::new` fails
pub fn run_without_shell(args: &[OsString]) -> Option<Result<()>> {
    let program = std::iter::once(OsString::from("cmd"));
    let flags = Cmd::try_parse_from(program.chain(args.iter().cloned())).ok()?;

    match flags.subcommand {
        MainCmd::Statusline => statusline::run(),
        MainCmd::Hook { subcommand } => hook::run(subcommand),
        _ => return None,
    }

    Some(Ok(()))
}

pub fn run(sh: &Shell, args: &[OsString]) -> Result<()> {
    debug!("cmd run args: {args:?}");

    let flags = Cmd::from_args(args)?;

    match flags.subcommand {
        MainCmd::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        MainCmd::Release(args) => bootstrap::release(sh, args),
        MainCmd::Update(flags) => update::run_with_flags(sh, flags),
        MainCmd::Config => bootstrap::config(sh),

        MainCmd::Bootstrap { mode } => {
            let bootstrap_flags = bootstrap::Bootstrap { mode };
            bootstrap::run_with_flags(sh, bootstrap_flags)
        }

        MainCmd::Cloudflare { subcommand } => {
            let cloudflare_flags = cloudflare::Cloudflare { subcommand };
            cloudflare::run_with_flags(sh, cloudflare_flags)
        }
        MainCmd::Aws { subcommand } => aws::run_with_flags(aws::Aws { subcommand }),
        MainCmd::Modal { subcommand } => modal::run_with_flags(modal::Modal { subcommand }),
        MainCmd::Billing(flags) => billing::run_with_flags(flags),
        MainCmd::Gcloud { subcommand } => {
            let gcloud_flags = gcloud::Gcloud { subcommand };
            gcloud::run_with_flags(sh, gcloud_flags)
        }
        MainCmd::Secret { subcommand } => {
            let secret_flags = secrets::Secrets { subcommand };
            secrets::run_with_flags(sh, secret_flags)
        }
        MainCmd::Terraform { subcommand } => {
            let terraform_flags = terraform::Terraform { subcommand };
            terraform::run_with_flags(sh, terraform_flags)
        }
        MainCmd::Vault { subcommand } => {
            let vault_flags = vault::Vault { subcommand };
            vault::run_with_flags(sh, vault_flags)
        }
        MainCmd::Generate { subcommand } => {
            let generate_flags = generate::Generate { subcommand };
            generate::run_with_flags(sh, generate_flags)
        }
        MainCmd::Install(args) => install::run_with_flags(sh, args),
        MainCmd::Git { subcommand } => git::run_with_flags(sh, git::Git { subcommand }),
        MainCmd::KillPort { port } => port::kill(port),
        MainCmd::Tmux { subcommand } => {
            let tmux_flags = tmux::Tmux { subcommand };
            tmux::run_with_flags(sh, tmux_flags)
        }
        MainCmd::PrContext(args) => crate::pr_context::run_with_flags(sh, args),
        MainCmd::BetterContext { args } => {
            let mut btx_args = vec![OsString::from("btx")];
            btx_args.extend(args);
            better_context::run(sh, &btx_args)
        }
        MainCmd::Crate { subcommand } => match subcommand {
            main_cmd::CrateCmd::Versions(flags) => crate_versions::run_with_flags(sh, flags),
        },
        MainCmd::File { subcommand } => {
            let file_flags = file::File { subcommand };
            file::run_with_flags(sh, file_flags)
        }
        MainCmd::Agy { subcommand } => agy::run(subcommand),
        MainCmd::Cursor { subcommand } => cursor::run(subcommand),
        MainCmd::Fleet { subcommand } => {
            let fleet_flags = fleet::Fleet { subcommand };
            fleet::run_with_flags(sh, fleet_flags)
        }
        MainCmd::Hook { subcommand } => {
            hook::run(subcommand);
            Ok(())
        }
        MainCmd::Statusline => {
            statusline::run();
            Ok(())
        }
        MainCmd::Ship { subcommand } => ship::run_with_flags(subcommand),
        MainCmd::Rules { subcommand } => instructions::run(subcommand),
        MainCmd::Skill { subcommand } => {
            let skill_flags = skill::Skill { subcommand };
            skill::run_with_flags(sh, skill_flags)
        }
        MainCmd::Mcp { subcommand } => {
            let mcp_flags = mcp::Mcp { subcommand };
            mcp::run_with_flags(sh, mcp_flags)
        }
        MainCmd::Pack { subcommand } => {
            let pack_flags = pack::Pack { subcommand };
            pack::run_with_flags(sh, pack_flags)
        }
        MainCmd::Codex { .. } => codex::run_with_args(sh, &args[1..]),
        MainCmd::Usage {
            json: false,
            command: None,
        } => codex::combined_usage(),
        MainCmd::Usage {
            json: true,
            command: None,
        } => codex::combined_usage_json(),
        MainCmd::Usage {
            json,
            command: Some(command),
        } => usage::run(command, json),
        MainCmd::UsageHistory { days, verbose } => codex::combined_usage_history(days, verbose),
        MainCmd::Sync { subcommand } => {
            let sync_flags = sync::Sync { subcommand };
            sync::run_with_flags(sh, sync_flags)
        }
        MainCmd::Cache { subcommand } => {
            let cache_flags = cache::Cache { subcommand };
            cache::run_with_flags(sh, cache_flags)
        }
        MainCmd::T3 { subcommand } => t3::run_with_flags(t3::T3 { subcommand }),
    }
}
