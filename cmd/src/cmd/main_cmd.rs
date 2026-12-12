use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Clone, Args)]
pub struct ReleaseArgs {
    /// Local project name (e.g., "jju")
    pub project: Option<String>,

    /// Install the given built cmd binary and refresh hardlinks
    #[arg(long, hide = true, value_name = "PATH")]
    pub install_built: Option<PathBuf>,

    /// Refresh hardlinks for the installed cmd binary
    #[arg(long, hide = true)]
    pub link_installed: bool,
}

#[derive(Debug, Clone, Parser)]
#[command(
    name = "cmd",
    about = "Command line utilities",
    arg_required_else_help = true
)]
pub struct Cmd {
    #[command(subcommand)]
    pub subcommand: MainCmd,
}

#[derive(Debug, Clone, Subcommand)]
#[command(subcommand_value_name = "COMMAND")]
pub enum MainCmd {
    /// Print the cmd version
    // a flag-style subcommand, so `-v`, `-V`, and `--version` work even though
    // a subcommand is otherwise required
    #[command(long_flag = "version", short_flag = 'v', short_flag_alias = 'V')]
    Version,

    /// Bootstrap dotfiles
    #[command(visible_alias = "bs", arg_required_else_help = true)]
    Bootstrap {
        mode: crate::cmd::bootstrap::BootstrapMode,
    },

    /// Release/update cmd binary, or release a local project
    #[command(visible_alias = "rel")]
    Release(#[command(flatten)] ReleaseArgs),

    /// Download the latest cmd release from GitHub if it is newer
    #[command(visible_alias = "up")]
    Update(#[command(flatten)] crate::cmd::update::Update),

    /// Configure dotfiles
    #[command(visible_alias = "cfg")]
    Config,

    /// Cloudflare API operations
    #[command(visible_alias = "cf", arg_required_else_help = true)]
    Cloudflare {
        #[command(subcommand)]
        subcommand: crate::cmd::cloudflare::CloudflareCmd,
    },

    /// AWS API operations
    #[command(arg_required_else_help = true)]
    Aws {
        #[command(subcommand)]
        subcommand: crate::cmd::aws::AwsCmd,
    },

    /// DigitalOcean API operations
    #[command(
        name = "digitalocean",
        visible_aliases = ["do", "digital-ocean"],
        arg_required_else_help = true
    )]
    DigitalOcean {
        #[command(subcommand)]
        subcommand: crate::cmd::digitalocean::DigitalOceanCmd,
    },

    /// Modal API operations
    #[command(visible_alias = "mo", arg_required_else_help = true)]
    Modal {
        #[command(subcommand)]
        subcommand: crate::cmd::modal::ModalCmd,
    },

    /// Show billing across cloud providers
    #[command(visible_alias = "b")]
    Billing(#[command(flatten)] crate::cmd::billing::Billing),

    /// Google Cloud operations
    #[command(visible_alias = "gc", arg_required_else_help = true)]
    Gcloud {
        #[command(subcommand)]
        subcommand: crate::cmd::gcloud::GcloudCmd,
    },

    /// Secret operations
    #[command(visible_alias = "sec", arg_required_else_help = true)]
    Secret {
        #[command(subcommand)]
        subcommand: crate::cmd::secrets::SecretsCmd,
    },

    /// Terraform operations
    #[command(visible_alias = "tf", arg_required_else_help = true)]
    Terraform {
        #[command(subcommand)]
        subcommand: crate::cmd::terraform::TerraformCmd,
    },

    /// Vault operations
    #[command(visible_alias = "va", arg_required_else_help = true)]
    Vault {
        #[command(subcommand)]
        subcommand: crate::cmd::vault::VaultCmd,
    },

    /// Generate code/files
    #[command(visible_alias = "gen", arg_required_else_help = true)]
    Generate {
        #[command(subcommand)]
        subcommand: crate::cmd::generate::GenerateCmd,
    },

    /// Install a tool from a GitHub release
    #[command(visible_alias = "i")]
    Install(#[command(flatten)] crate::cmd::install::Install),

    /// Git helpers, such as deleting merged branches and their worktrees
    #[command(visible_alias = "g", arg_required_else_help = true)]
    Git {
        #[command(subcommand)]
        subcommand: crate::cmd::git::GitCmd,
    },

    /// Kill the processes listening on a TCP port
    #[command(visible_alias = "kp")]
    KillPort { port: u16 },

    /// Tmux operations
    #[command(visible_alias = "tm", arg_required_else_help = true)]
    Tmux {
        #[command(subcommand)]
        subcommand: crate::cmd::tmux::TmuxCmd,
    },

    /// Fetch PR comments and their code references from GitHub
    #[command(visible_alias = "prc")]
    PrContext(#[command(flatten)] crate::pr_context::Args),

    /// Clone/update a repo for agent exploration
    #[command(visible_aliases = ["agent", "bc", "btx"])]
    BetterContext {
        /// Args forwarded to btx (`owner/repo`, flags, or `info <repo>`)
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<std::ffi::OsString>,
    },

    /// Codex CLI profile management
    #[command(visible_alias = "cx", arg_required_else_help = true)]
    Codex {
        #[command(subcommand)]
        subcommand: crate::cmd::codex::CodexCmd,
    },

    /// Show Codex and Claude Code usage together
    #[command(visible_alias = "u")]
    Usage {
        /// Print the same view as JSON, without saving a history sample
        #[arg(long)]
        json: bool,
    },

    /// Show saved Codex and Claude Code usage samples
    #[command(visible_alias = "uh")]
    UsageHistory {
        /// Number of local calendar days to show
        #[arg(short, long, default_value_t = 2)]
        days: usize,

        /// Show every saved sample instead of daily summaries
        #[arg(short, long)]
        verbose: bool,
    },

    /// Crate operations (crates.io)
    #[command(visible_alias = "cr", arg_required_else_help = true)]
    Crate {
        #[command(subcommand)]
        subcommand: CrateCmd,
    },

    /// File encryption/decryption operations
    #[command(visible_alias = "f", arg_required_else_help = true)]
    File {
        #[command(subcommand)]
        subcommand: crate::cmd::file::FileCmd,
    },

    /// Antigravity (agy) operations, such as importing its conversations into the chat history
    #[command(arg_required_else_help = true)]
    Agy {
        #[command(subcommand)]
        subcommand: crate::cmd::agy::AgyCmd,
    },

    /// Import Cursor agent runs into the chat history
    Cursor {
        #[command(subcommand)]
        subcommand: crate::cmd::cursor::CursorCmd,
    },

    /// ai5090 fleet operations
    #[command(visible_alias = "fl", arg_required_else_help = true)]
    Fleet {
        #[command(subcommand)]
        subcommand: crate::cmd::fleet::FleetCmd,
    },

    /// Agent harness hooks, such as `cmd hook claude pre-tool-use`
    #[command(visible_alias = "hk", arg_required_else_help = true)]
    Hook {
        #[command(subcommand)]
        subcommand: crate::cmd::hook::HookCmd,
    },

    /// Print the Claude Code status line for the session JSON on stdin
    #[command(visible_alias = "sl")]
    Statusline,

    /// Plans /ship runs, waits for a PR's CI or a workflow run, and reports
    /// failing checks, for the ship and gh-fix-ci skills
    #[command(visible_alias = "sh", arg_required_else_help = true)]
    Ship {
        #[command(subcommand)]
        subcommand: crate::cmd::ship::ShipCmd,
    },

    /// Render or check CLAUDE.md and AGENTS.md from agents/instructions
    #[command(visible_alias = "ru", arg_required_else_help = true)]
    Rules {
        #[command(subcommand)]
        subcommand: crate::cmd::instructions::InstructionsCmd,
    },

    /// Manage reusable agent skills
    #[command(visible_alias = "sk", arg_required_else_help = true)]
    Skill {
        #[command(subcommand)]
        subcommand: crate::cmd::skill::SkillCmd,
    },

    /// Manage reusable project MCP servers
    #[command(arg_required_else_help = true)]
    Mcp {
        #[command(subcommand)]
        subcommand: crate::cmd::mcp::McpCmd,
    },

    /// Add reusable project packs of skills and MCPs
    #[command(visible_alias = "pk", arg_required_else_help = true)]
    Pack {
        #[command(subcommand)]
        subcommand: crate::cmd::pack::PackCmd,
    },

    /// Sync files and directories via iCloud
    #[command(visible_alias = "sy", arg_required_else_help = true)]
    Sync {
        #[command(subcommand)]
        subcommand: crate::cmd::sync::SyncCmd,
    },

    /// Symlink folders onto CacheDisk (dev-cache)
    #[command(visible_alias = "ca", arg_required_else_help = true)]
    Cache {
        #[command(subcommand)]
        subcommand: crate::cmd::cache::CacheCmd,
    },

    /// T3 Code operations
    #[command(arg_required_else_help = true)]
    T3 {
        #[command(subcommand)]
        subcommand: crate::cmd::t3::T3Cmd,
    },
}

#[derive(Debug, Clone, Subcommand)]
pub enum CrateCmd {
    /// Fetch latest versions for crates from crates.io
    #[command(visible_alias = "v")]
    Versions(#[command(flatten)] crate::cmd::crate_versions::CrateVersions),
}

impl Cmd {
    pub fn from_args(args: &[std::ffi::OsString]) -> eyre::Result<Self> {
        use clap::Parser;
        let mut full_args = vec![std::ffi::OsString::from("cmd")];
        full_args.extend_from_slice(args);
        match Self::try_parse_from(full_args) {
            Ok(cmd) => Ok(cmd),
            Err(err) => {
                let _ = err.print();
                std::process::exit(err.exit_code());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use clap::Parser;

    use super::{Cmd, MainCmd};
    use crate::cmd::agent_target::AgentTarget;
    use crate::cmd::aws::AwsCmd;
    use crate::cmd::billing::{BillingCmd, BillingOutput};
    use crate::cmd::cloudflare::{BillingProduct, CloudflareCmd, RedirectCmd};
    use crate::cmd::digitalocean::DigitalOceanCmd;
    use crate::cmd::fleet::FleetCmd;
    use crate::cmd::mcp::McpCmd;
    use crate::cmd::modal::ModalCmd;
    use crate::cmd::pack::PackCmd;
    use crate::cmd::skill::SkillCmd;

    #[test]
    fn command_tree_has_no_clashing_names_or_aliases() {
        use clap::CommandFactory;

        // clap checks only the subcommands a parse walks, so check them all here
        Cmd::command().debug_assert();
    }

    #[test]
    fn short_aliases_reach_nested_commands() {
        for (words, want) in [
            (&["sh", "wp", "5"][..], "ship watch-pr"),
            (&["sh", "cif", "5"][..], "ship ci-failures"),
            (&["sh", "p", "--", "+sol -deploy"][..], "ship plan"),
            (&["fl", "up"][..], "fleet update"),
            (&["tm", "p", "w"][..], "tmux picker"),
        ] {
            let cmd = Cmd::try_parse_from(std::iter::once("cmd").chain(words.iter().copied()))
                .unwrap_or_else(|error| panic!("{words:?}: {error}"));

            let parsed = match cmd.subcommand {
                MainCmd::Ship {
                    subcommand: crate::cmd::ship::ShipCmd::WatchPr(_),
                } => "ship watch-pr",
                MainCmd::Ship {
                    subcommand: crate::cmd::ship::ShipCmd::CiFailures(_),
                } => "ship ci-failures",
                MainCmd::Ship {
                    subcommand: crate::cmd::ship::ShipCmd::Plan(_),
                } => "ship plan",
                MainCmd::Fleet {
                    subcommand: FleetCmd::Update { .. },
                } => "fleet update",
                MainCmd::Tmux {
                    subcommand:
                        crate::cmd::tmux::TmuxCmd::Picker {
                            kind: crate::cmd::tmux::PickerKind::Window,
                        },
                } => "tmux picker",
                other => panic!("{words:?} parsed as {other:?}"),
            };
            assert_eq!(parsed, want, "{words:?}");
        }
    }

    #[test]
    fn parses_skill_add_without_names() {
        let cmd = Cmd::from_args(&[OsString::from("skill"), OsString::from("add")]).unwrap();

        let MainCmd::Skill { subcommand } = cmd.subcommand else {
            panic!("expected skill command");
        };

        assert!(matches!(
            subcommand,
            SkillCmd::Add {
                agent: None,
                skills
            } if skills.is_empty()
        ));
    }

    #[test]
    fn parses_skill_add_with_names() {
        let cmd = Cmd::from_args(&[
            OsString::from("skill"),
            OsString::from("add"),
            OsString::from("alpha"),
            OsString::from("beta"),
        ])
        .unwrap();

        let MainCmd::Skill { subcommand } = cmd.subcommand else {
            panic!("expected skill command");
        };

        assert!(matches!(
            subcommand,
            SkillCmd::Add {
                agent: None,
                skills
            } if skills == ["alpha", "beta"]
        ));
    }

    #[test]
    fn parses_cloudflare_redirect_www_to_apex() {
        let cmd = Cmd::from_args(&[
            OsString::from("cloudflare"),
            OsString::from("redirect"),
            OsString::from("www-to-apex"),
            OsString::from("example.com"),
            OsString::from("--zone-id"),
            OsString::from("zone-id"),
        ])
        .unwrap();

        let MainCmd::Cloudflare { subcommand } = cmd.subcommand else {
            panic!("expected cloudflare command");
        };

        let CloudflareCmd::Redirect { subcommand } = subcommand else {
            panic!("expected redirect command");
        };

        assert!(
            matches!(subcommand, RedirectCmd::WwwToApex(args) if args.zone == "example.com" && args.zone_id.as_deref() == Some("zone-id"))
        );
    }

    #[test]
    fn parses_cloudflare_redirect_list() {
        let cmd = Cmd::from_args(&[
            OsString::from("cf"),
            OsString::from("redirect"),
            OsString::from("list"),
            OsString::from("www.example.com"),
        ])
        .unwrap();

        let MainCmd::Cloudflare { subcommand } = cmd.subcommand else {
            panic!("expected cloudflare command");
        };

        let CloudflareCmd::Redirect { subcommand } = subcommand else {
            panic!("expected redirect command");
        };

        assert!(matches!(subcommand, RedirectCmd::List(args) if args.zone == "www.example.com"));
    }

    #[test]
    fn parses_cloudflare_billing_with_product_filters() {
        let cmd = Cmd::from_args(&[
            OsString::from("cf"),
            OsString::from("billing"),
            OsString::from("--account-id"),
            OsString::from("account-id"),
            OsString::from("--api-token"),
            OsString::from("token"),
            OsString::from("--output"),
            OsString::from("json"),
            OsString::from("--product"),
            OsString::from("r2"),
            OsString::from("--products"),
            OsString::from("workers,do,r2"),
            OsString::from("--verbose"),
        ])
        .unwrap();

        let MainCmd::Cloudflare { subcommand } = cmd.subcommand else {
            panic!("expected cloudflare command");
        };

        let CloudflareCmd::Billing(args) = subcommand else {
            panic!("expected billing command");
        };

        assert!(
            args.account_id.as_deref() == Some("account-id")
                && args.api_token.as_deref() == Some("token")
                && args.output == BillingOutput::Json
                && args.verbose
                && args.products
                    == [
                        BillingProduct::R2,
                        BillingProduct::Workers,
                        BillingProduct::DurableObjects,
                        BillingProduct::R2,
                    ]
        );
    }

    #[test]
    fn rejects_unknown_cloudflare_billing_product() {
        let result = Cmd::try_parse_from([
            OsString::from("cmd"),
            OsString::from("cf"),
            OsString::from("billing"),
            OsString::from("--product"),
            OsString::from("unknown"),
        ]);

        assert!(result.is_err());
    }

    #[test]
    fn parses_aws_billing_filters() {
        let cmd = Cmd::from_args(&[
            OsString::from("aws"),
            OsString::from("billing"),
            OsString::from("--profile"),
            OsString::from("billing"),
            OsString::from("--service"),
            OsString::from("Amazon Simple Storage Service"),
            OsString::from("--services"),
            OsString::from("EC2 - Other,AWS Key Management Service"),
            OsString::from("--verbose"),
            OsString::from("--output"),
            OsString::from("json"),
        ])
        .unwrap();

        let MainCmd::Aws { subcommand } = cmd.subcommand else {
            panic!("expected AWS command");
        };
        let AwsCmd::Billing(args) = subcommand;

        assert_eq!(args.profile.as_deref(), Some("billing"));
        assert_eq!(
            args.services,
            [
                "Amazon Simple Storage Service",
                "EC2 - Other",
                "AWS Key Management Service"
            ]
        );
        assert!(args.verbose);
        assert_eq!(args.output, BillingOutput::Json);
    }

    #[test]
    fn parses_digitalocean_billing_alias_and_filters() {
        let cmd = Cmd::from_args(&[
            OsString::from("do"),
            OsString::from("billing"),
            OsString::from("--api-token"),
            OsString::from("token"),
            OsString::from("--products"),
            OsString::from("Droplets,Spaces Subscription"),
        ])
        .unwrap();

        let MainCmd::DigitalOcean { subcommand } = cmd.subcommand else {
            panic!("expected DigitalOcean command");
        };
        let DigitalOceanCmd::Billing(args) = subcommand;

        assert_eq!(args.api_token.as_deref(), Some("token"));
        assert_eq!(args.products, ["Droplets", "Spaces Subscription"]);
        assert!(!args.verbose);
        assert_eq!(args.output, BillingOutput::Human);
    }

    #[test]
    fn parses_combined_billing_overview() {
        let cmd = Cmd::from_args(&[
            OsString::from("billing"),
            OsString::from("--output"),
            OsString::from("json"),
        ])
        .unwrap();

        let MainCmd::Billing(args) = cmd.subcommand else {
            panic!("expected combined billing command");
        };

        assert!(args.subcommand.is_none());
        assert_eq!(args.output, BillingOutput::Json);
    }

    #[test]
    fn parses_billing_overview_through_the_short_alias() {
        let cmd = Cmd::from_args(&[OsString::from("b")]).unwrap();

        let MainCmd::Billing(args) = cmd.subcommand else {
            panic!("expected combined billing command");
        };

        assert!(args.subcommand.is_none());
        assert_eq!(args.output, BillingOutput::Human);
    }

    #[test]
    fn parses_combined_billing_cloudflare_alias() {
        let cmd = Cmd::from_args(&[
            OsString::from("billing"),
            OsString::from("cf"),
            OsString::from("--account-id"),
            OsString::from("account-id"),
            OsString::from("--api-token"),
            OsString::from("token"),
            OsString::from("--product"),
            OsString::from("r2"),
            OsString::from("--output"),
            OsString::from("json"),
        ])
        .unwrap();

        let MainCmd::Billing(args) = cmd.subcommand else {
            panic!("expected combined billing command");
        };
        let Some(BillingCmd::Cloudflare(args)) = args.subcommand else {
            panic!("expected Cloudflare billing command");
        };

        assert_eq!(args.account_id.as_deref(), Some("account-id"));
        assert_eq!(args.api_token.as_deref(), Some("token"));
        assert_eq!(args.products, [BillingProduct::R2]);
        assert_eq!(args.output, BillingOutput::Json);
    }

    #[test]
    fn parses_combined_billing_digitalocean_alias() {
        let cmd = Cmd::from_args(&[
            OsString::from("billing"),
            OsString::from("do"),
            OsString::from("--api-token"),
            OsString::from("token"),
            OsString::from("--product"),
            OsString::from("Droplets"),
        ])
        .unwrap();

        let MainCmd::Billing(args) = cmd.subcommand else {
            panic!("expected combined billing command");
        };
        let Some(BillingCmd::DigitalOcean(args)) = args.subcommand else {
            panic!("expected DigitalOcean billing command");
        };

        assert_eq!(args.api_token.as_deref(), Some("token"));
        assert_eq!(args.products, ["Droplets"]);
    }

    #[test]
    fn parses_combined_billing_aws() {
        let cmd = Cmd::from_args(&[
            OsString::from("billing"),
            OsString::from("aws"),
            OsString::from("--profile"),
            OsString::from("billing"),
            OsString::from("--service"),
            OsString::from("Amazon Simple Storage Service"),
        ])
        .unwrap();

        let MainCmd::Billing(args) = cmd.subcommand else {
            panic!("expected combined billing command");
        };
        let Some(BillingCmd::Aws(args)) = args.subcommand else {
            panic!("expected AWS billing command");
        };

        assert_eq!(args.profile.as_deref(), Some("billing"));
        assert_eq!(args.services, ["Amazon Simple Storage Service"]);
    }

    #[test]
    fn parses_personal_gcp_billing() {
        for (alias, format, output) in [
            ("b", "json", BillingOutput::Json),
            ("billing", "human", BillingOutput::Human),
        ] {
            let cmd = Cmd::from_args(
                &[alias, "gcp", "--output", format, "--no-live"].map(OsString::from),
            )
            .unwrap();
            let MainCmd::Billing(args) = cmd.subcommand else {
                panic!("expected combined billing command");
            };
            let Some(BillingCmd::Gcp(args)) = args.subcommand else {
                panic!("expected GCP billing command");
            };
            assert_eq!(args.output, output);
            assert!(args.no_live);
        }
    }

    #[test]
    fn parses_modal_billing_with_bucket_filters() {
        let cmd = Cmd::from_args(&[
            OsString::from("modal"),
            OsString::from("billing"),
            OsString::from("--profile"),
            OsString::from("work"),
            OsString::from("--buckets"),
            OsString::from("deployed_apps,volumes"),
            OsString::from("--verbose"),
        ])
        .unwrap();

        let MainCmd::Modal { subcommand } = cmd.subcommand else {
            panic!("expected Modal command");
        };
        let ModalCmd::Billing(args) = subcommand;

        assert_eq!(args.profile.as_deref(), Some("work"));
        assert_eq!(args.buckets, ["deployed_apps", "volumes"]);
        assert!(args.verbose);
        assert_eq!(args.output, BillingOutput::Human);
    }

    #[test]
    fn parses_combined_billing_modal() {
        let cmd = Cmd::from_args(&[
            OsString::from("billing"),
            OsString::from("modal"),
            OsString::from("--bucket"),
            OsString::from("volumes"),
            OsString::from("--output"),
            OsString::from("json"),
        ])
        .unwrap();

        let MainCmd::Billing(args) = cmd.subcommand else {
            panic!("expected combined billing command");
        };
        let Some(BillingCmd::Modal(args)) = args.subcommand else {
            panic!("expected Modal billing command");
        };

        assert_eq!(args.buckets, ["volumes"]);
        assert_eq!(args.output, BillingOutput::Json);
    }

    #[test]
    fn parses_skill_add_for_claude() {
        let cmd = Cmd::from_args(&[
            OsString::from("skill"),
            OsString::from("add"),
            OsString::from("--agent"),
            OsString::from("claude"),
            OsString::from("alpha"),
        ])
        .unwrap();

        let MainCmd::Skill { subcommand } = cmd.subcommand else {
            panic!("expected skill command");
        };

        assert!(matches!(
            subcommand,
            SkillCmd::Add {
                agent: Some(AgentTarget::Claude),
                skills
            } if skills == ["alpha"]
        ));
    }

    #[test]
    fn parses_mcp_add_without_names() {
        let cmd = Cmd::from_args(&[OsString::from("mcp"), OsString::from("add")]).unwrap();

        let MainCmd::Mcp { subcommand } = cmd.subcommand else {
            panic!("expected mcp command");
        };

        assert!(matches!(subcommand, McpCmd::Add { agent: None, mcps } if mcps.is_empty()));
    }

    #[test]
    fn parses_every_version_spelling() {
        for arg in ["version", "-v", "-V", "--version"] {
            let cmd = Cmd::from_args(&[OsString::from(arg)]).unwrap();
            assert!(matches!(cmd.subcommand, MainCmd::Version), "{arg}");
        }
    }

    #[test]
    fn parses_install_tool() {
        let cmd = Cmd::from_args(&[OsString::from("install"), OsString::from("smrze")]).unwrap();

        let MainCmd::Install(args) = cmd.subcommand else {
            panic!("expected install command");
        };

        assert_eq!(args.tool, "smrze");
        assert!(!args.force);
    }

    #[test]
    fn parses_install_alias() {
        let cmd = Cmd::from_args(&[OsString::from("i"), OsString::from("rustywind")]).unwrap();

        let MainCmd::Install(args) = cmd.subcommand else {
            panic!("expected install command");
        };

        assert_eq!(args.tool, "rustywind");
    }

    #[test]
    fn parses_mcp_add_with_names() {
        let cmd = Cmd::from_args(&[
            OsString::from("mcp"),
            OsString::from("add"),
            OsString::from("xcodebuildmcp"),
        ])
        .unwrap();

        let MainCmd::Mcp { subcommand } = cmd.subcommand else {
            panic!("expected mcp command");
        };

        assert!(
            matches!(subcommand, McpCmd::Add { agent: None, mcps } if mcps == ["xcodebuildmcp"])
        );
    }

    #[test]
    fn parses_mcp_add_for_claude() {
        let cmd = Cmd::from_args(&[
            OsString::from("mcp"),
            OsString::from("add"),
            OsString::from("--agent"),
            OsString::from("claude"),
            OsString::from("xcodebuildmcp"),
        ])
        .unwrap();

        let MainCmd::Mcp { subcommand } = cmd.subcommand else {
            panic!("expected mcp command");
        };

        assert!(matches!(
            subcommand,
            McpCmd::Add {
                agent: Some(AgentTarget::Claude),
                mcps
            } if mcps == ["xcodebuildmcp"]
        ));
    }

    #[test]
    fn parses_pack_add_without_names() {
        let cmd = Cmd::from_args(&[OsString::from("pack"), OsString::from("add")]).unwrap();

        let MainCmd::Pack { subcommand } = cmd.subcommand else {
            panic!("expected pack command");
        };

        assert!(matches!(
            subcommand,
            PackCmd::Add {
                agent: None,
                packs
            } if packs.is_empty()
        ));
    }

    #[test]
    fn parses_pack_add_with_names() {
        let cmd = Cmd::from_args(&[
            OsString::from("pack"),
            OsString::from("add"),
            OsString::from("web"),
            OsString::from("native"),
        ])
        .unwrap();

        let MainCmd::Pack { subcommand } = cmd.subcommand else {
            panic!("expected pack command");
        };

        assert!(matches!(
            subcommand,
            PackCmd::Add {
                agent: None,
                packs
            } if packs == ["web", "native"]
        ));
    }

    #[test]
    fn parses_pack_add_for_claude() {
        let cmd = Cmd::from_args(&[
            OsString::from("pack"),
            OsString::from("add"),
            OsString::from("--agent"),
            OsString::from("claude"),
            OsString::from("web"),
        ])
        .unwrap();

        let MainCmd::Pack { subcommand } = cmd.subcommand else {
            panic!("expected pack command");
        };

        assert!(matches!(
            subcommand,
            PackCmd::Add {
                agent: Some(AgentTarget::Claude),
                packs
            } if packs == ["web"]
        ));
    }

    #[test]
    fn parses_pack_refresh_all() {
        let cmd = Cmd::from_args(&[
            OsString::from("pack"),
            OsString::from("refresh"),
            OsString::from("--all"),
        ])
        .unwrap();

        let MainCmd::Pack { subcommand } = cmd.subcommand else {
            panic!("expected pack command");
        };

        assert!(matches!(subcommand, PackCmd::Refresh { all: true }));
    }

    #[test]
    fn parses_pack_refresh_current() {
        let cmd = Cmd::from_args(&[OsString::from("pack"), OsString::from("refresh")]).unwrap();

        let MainCmd::Pack { subcommand } = cmd.subcommand else {
            panic!("expected pack command");
        };

        assert!(matches!(subcommand, PackCmd::Refresh { all: false }));
    }

    #[test]
    fn parses_fleet_dotfiles_up() {
        let cmd =
            Cmd::from_args(&[OsString::from("fleet"), OsString::from("dotfiles-up")]).unwrap();

        let MainCmd::Fleet { subcommand } = cmd.subcommand else {
            panic!("expected fleet command");
        };

        assert!(matches!(subcommand, FleetCmd::DotfilesUp));
    }

    #[test]
    fn parses_fleet_dfu_alias() {
        let cmd = Cmd::from_args(&[OsString::from("fleet"), OsString::from("dfu")]).unwrap();

        let MainCmd::Fleet { subcommand } = cmd.subcommand else {
            panic!("expected fleet command");
        };

        assert!(matches!(subcommand, FleetCmd::DotfilesUp));
    }

    #[test]
    fn parses_fleet_update_as_safe_by_default() {
        let cmd = Cmd::from_args(&[OsString::from("fleet"), OsString::from("update")]).unwrap();

        let MainCmd::Fleet { subcommand } = cmd.subcommand else {
            panic!("expected fleet command");
        };

        assert!(matches!(
            subcommand,
            FleetCmd::Update {
                all: false,
                local: false
            }
        ));
    }

    #[test]
    fn parses_fleet_update_all() {
        let cmd = Cmd::from_args(&[
            OsString::from("fleet"),
            OsString::from("update"),
            OsString::from("--all"),
        ])
        .unwrap();

        let MainCmd::Fleet { subcommand } = cmd.subcommand else {
            panic!("expected fleet command");
        };

        assert!(matches!(
            subcommand,
            FleetCmd::Update {
                all: true,
                local: false
            }
        ));
    }

    #[test]
    fn fleet_update_local_excludes_all() {
        let local = Cmd::try_parse_from(["cmd", "fleet", "update", "--local"]).unwrap();
        let MainCmd::Fleet { subcommand } = local.subcommand else {
            panic!("expected fleet command");
        };
        assert!(matches!(
            subcommand,
            FleetCmd::Update {
                all: false,
                local: true
            }
        ));

        assert!(Cmd::try_parse_from(["cmd", "fleet", "update", "--local", "--all"]).is_err());
    }

    #[test]
    fn rejects_removed_fleet_maintain() {
        // from_args exits the process on parse errors, so parse directly
        let result = Cmd::try_parse_from(["cmd", "fleet", "maintain"]);

        assert!(result.is_err());
    }
}
