//! Shared ClickHouse connection and conversation rows
pub(crate) mod clickhouse;
pub(crate) mod rows;
use clap::Args;
use clickhouse::ClickHouse;
use eyre::{Result, WrapErr};
use std::{
    fs,
    path::{Path, PathBuf},
};
/// Where the chat history ClickHouse is and how to sign in to it
#[derive(Debug, Clone, Args)]
pub struct ConnectionArgs {
    #[arg(long, default_value = "http://forge.camel-scylla.ts.net:8123")]
    pub(crate) endpoint: String,

    #[arg(long, default_value = "chat")]
    pub(crate) user: String,

    /// Defaults to ~/.config/chat-history/password
    #[arg(long)]
    pub(crate) password_file: Option<PathBuf>,
}

impl ConnectionArgs {
    pub(crate) fn connect(&self, home: &Path) -> Result<ClickHouse> {
        let password_file = self
            .password_file
            .clone()
            .unwrap_or_else(|| home.join(".config/chat-history/password"));
        let password = fs::read_to_string(&password_file).wrap_err_with(|| {
            format!(
                "reading the ClickHouse password from {}",
                password_file.display()
            )
        })?;

        ClickHouse::new(&self.endpoint, &self.user, password.trim())
    }
}
