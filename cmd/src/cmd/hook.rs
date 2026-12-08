//! Hooks that agent harnesses run around tool calls

pub mod agy;
pub mod claude;

use clap::Subcommand;

#[derive(Debug, Clone, Subcommand)]
pub enum HookCmd {
    /// Run an Antigravity hook: read the hook input on stdin and print its decision
    #[command(visible_alias = "a")]
    Agy {
        #[arg(value_enum)]
        event: agy::Event,
    },
    /// Run a Claude Code hook: read the hook input on stdin and print its decision
    #[command(visible_alias = "c")]
    Claude {
        #[arg(value_enum)]
        event: claude::Event,
    },
}

pub fn run(subcommand: HookCmd) {
    match subcommand {
        HookCmd::Agy { event } => agy::run(event),
        HookCmd::Claude { event } => claude::run(event),
    }
}
