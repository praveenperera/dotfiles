//! Inserting NDJSON rows and reading single values over ClickHouse's HTTP interface

use std::time::Duration;

use eyre::{bail, Result, WrapErr};
use reqwest::Client;
use url::Url;

use crate::runtime::current_thread_runtime;

pub struct ClickHouse {
    // reqwest binds connections to the runtime that opened them, so every insert uses this one
    runtime: tokio::runtime::Runtime,
    client: Client,
    endpoint: String,
    user: String,
    password: String,
}

impl ClickHouse {
    pub fn new(endpoint: &str, user: &str, password: &str) -> Result<Self> {
        // no idle pool: the runtime only turns inside block_on, so a pooled connection never sees
        // ClickHouse close it after keep_alive_timeout, and the next POST hits a broken pipe
        let client = Client::builder()
            .timeout(Duration::from_secs(600))
            .pool_max_idle_per_host(0)
            .build()?;

        Ok(Self {
            runtime: current_thread_runtime()?,
            client,
            endpoint: endpoint.trim_end_matches('/').to_owned(),
            user: user.to_owned(),
            password: password.to_owned(),
        })
    }

    /// Runs a query and returns its output as text, with each `(name, value)` bound to a
    /// `{name:Type}` placeholder in the query so values are never spliced into it
    pub fn select(&self, query: &str, params: &[(&str, &str)]) -> Result<String> {
        let mut url = Url::parse(&format!("{}/", self.endpoint))?;
        for (name, value) in params {
            url.query_pairs_mut()
                .append_pair(&format!("param_{name}"), value);
        }

        // the query goes in the body: ClickHouse 26 refuses a POST with no body, since reqwest
        // sends an empty one without a Content-Length header
        self.send(url, query.as_bytes().to_vec(), "running a query")
    }

    /// Inserts rows into `chat.<table>`, waiting until ClickHouse has written them
    pub fn insert(&self, table: &str, rows: &[u8]) -> Result<()> {
        if rows.is_empty() {
            return Ok(());
        }

        // ClickHouse drops an insert whose rows match one of the last 10,000, which would make an
        // upload after deleting rows silently do nothing; this never retries an insert, and the
        // tables' ReplacingMergeTree collapses rows a repeated run sends again
        let query = format!("INSERT INTO chat.{table} FORMAT JSONEachRow");
        let url = Url::parse_with_params(
            &format!("{}/", self.endpoint),
            [
                ("query", query.as_str()),
                ("insert_deduplicate", "0"),
                ("wait_end_of_query", "1"),
            ],
        )?;

        self.send(url, rows.to_vec(), &format!("inserting into chat.{table}"))?;
        Ok(())
    }

    fn send(&self, url: Url, body: Vec<u8>, doing: &str) -> Result<String> {
        let request = self
            .client
            .post(url)
            .header("X-ClickHouse-User", &self.user)
            .header("X-ClickHouse-Key", &self.password)
            .body(body);

        let (status, text) = self
            .runtime
            .block_on(async {
                let response = request.send().await?;
                let status = response.status();
                // a reply cut off after its status is an error, not an empty answer
                Ok::<_, reqwest::Error>((status, response.text().await?))
            })
            .wrap_err_with(|| doing.to_owned())?;

        if !status.is_success() || text.contains("DB::Exception") {
            bail!("ClickHouse refused {doing} ({status}): {}", text.trim());
        }

        Ok(text)
    }
}
