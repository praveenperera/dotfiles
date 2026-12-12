//! Match the Cursor Agent API's local turns to imported SDK runs
//!
//! Local turn UUIDs differ from SDK run IDs. Only accept a unique match on the
//! agent and all four token counts in both sources. A missing cost can arrive later

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

use eyre::{ensure, ContextCompat, Result, WrapErr};
use reqwest::{redirect::Policy, Client, StatusCode, Url};
use serde::{Deserialize, Serialize};

use super::{ClickHouse, ConnectionArgs};
use crate::runtime::current_thread_runtime;

#[derive(Debug, Clone, clap::Args)]
pub struct Args {
    #[command(flatten)]
    connection: ConnectionArgs,
    /// Defaults to ~/.config/chat-history/cursor-api-key
    #[arg(long)]
    api_key_file: Option<PathBuf>,
    /// Check for unbilled runs once an hour
    #[arg(long)]
    watch: bool,
}

// keep already matched runs in each agent's uniqueness check, even on a retry
const RUNS: &str = "SELECT substring(session_id,8) AS agent, request_id,
    input_tokens, output_tokens, cache_read_tokens, cache_write_tokens,
    toBool(request_id IN (SELECT request_id FROM chat.cursor_billing)) AS stored
    FROM chat.requests FINAL WHERE format='cursor' AND usage_available
    FORMAT JSONEachRow SETTINGS output_format_json_quote_64bit_integers=0";

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tokens {
    #[serde(alias = "input_tokens")]
    input_tokens: u64,
    #[serde(alias = "output_tokens")]
    output_tokens: u64,
    #[serde(alias = "cache_read_tokens")]
    cache_read_tokens: u64,
    #[serde(alias = "cache_write_tokens")]
    cache_write_tokens: u64,
}

#[derive(Deserialize)]
struct Run {
    agent: String,
    request_id: String,
    #[serde(flatten)]
    tokens: Tokens,
    stored: bool,
}

#[derive(Deserialize)]
struct Report {
    runs: Vec<Turn>,
}

#[derive(Deserialize)]
struct Turn {
    usage: RemoteUsage,
    cost: Option<Cost>,
}

#[derive(Deserialize)]
struct RemoteUsage {
    #[serde(flatten)]
    tokens: Tokens,
    #[serde(rename = "totalTokens")]
    total: u64,
}

impl RemoteUsage {
    fn inclusive(&self) -> Result<Tokens> {
        // the API documents input excluding cache activity, whereas the SDK
        // includes it. Require the reported total to identify the convention
        let mut t = self.tokens;
        let input = self
            .total
            .checked_sub(t.output_tokens)
            .wrap_err("invalid Cursor total")?;
        let cached = t
            .cache_read_tokens
            .checked_add(t.cache_write_tokens)
            .wrap_err("invalid Cursor cache count")?;
        ensure!(
            input >= cached && (input == t.input_tokens || input - cached == t.input_tokens),
            "inconsistent Cursor token counts"
        );
        t.input_tokens = input;
        Ok(t)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cost {
    raw_cost_cents: f64,
    charged_cents: f64,
}

#[derive(Serialize)]
struct Bill<'a> {
    request_id: &'a str,
    raw_cents: f64,
    charged_cents: f64,
}

fn match_bills<'a>(runs: &'a [Run], report: &Report) -> Result<Vec<Bill<'a>>> {
    let mut local = HashMap::new();
    for run in runs {
        local
            .entry(run.tokens)
            .and_modify(|r| *r = None)
            .or_insert(Some(run));
    }
    let mut remote = HashMap::new();
    for turn in &report.runs {
        remote
            .entry(turn.usage.inclusive()?)
            .and_modify(|c| *c = None)
            .or_insert(turn.cost.as_ref());
    }
    let mut bills = Vec::new();
    for (tokens, cost) in remote {
        let (Some(Some(run)), Some(cost)) = (local.get(&tokens), cost) else {
            continue;
        };
        if run.stored || (tokens.input_tokens == 0 && tokens.output_tokens == 0) {
            continue;
        }
        ensure!(
            cost.raw_cost_cents >= 0. && cost.charged_cents >= 0.,
            "negative Cursor cost"
        );
        bills.push(Bill {
            request_id: &run.request_id,
            raw_cents: cost.raw_cost_cents,
            charged_cents: cost.charged_cents,
        });
    }
    Ok(bills)
}

fn sync(db: &ClickHouse, key: &str, base: &str) -> Result<()> {
    let mut agents = BTreeMap::<String, Vec<Run>>::new();
    for line in db.select(RUNS, &[])?.lines() {
        let run: Run = serde_json::from_str(line)?;
        agents.entry(run.agent.clone()).or_default().push(run);
    }
    let runtime = current_thread_runtime()?;
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .redirect(Policy::none())
        .build()?;
    let mut checked = 0;
    let mut matched = 0;
    let mut errors = 0;
    let mut buffer = Vec::new();
    for (agent, runs) in agents {
        if runs.iter().all(|r| r.stored) {
            continue;
        }
        if checked > 0 {
            // Cursor allows 300 agent usage requests per minute
            thread::sleep(Duration::from_millis(210));
        }
        checked += 1;
        let mut url = Url::parse(base)?;
        url.path_segments_mut()
            .expect("HTTP URL")
            .extend(["v1", "agents", &agent, "usage"]);
        let response = runtime.block_on(async {
            let reply = client.get(url).bearer_auth(key).send().await?;
            match reply.status() {
                StatusCode::NOT_FOUND => Ok(None),
                _ => reply.error_for_status()?.json::<Report>().await.map(Some),
            }
        });
        let report = match response {
            Ok(Some(report)) => report,
            Ok(None) => continue,
            Err(error) => {
                errors += 1;
                eprintln!("Cursor usage: {error}");
                if matches!(
                    error.status(),
                    Some(
                        StatusCode::TOO_MANY_REQUESTS
                            | StatusCode::UNAUTHORIZED
                            | StatusCode::FORBIDDEN
                    )
                ) {
                    break;
                }
                continue;
            }
        };
        for bill in match_bills(&runs, &report)? {
            serde_json::to_writer(&mut buffer, &bill)?;
            buffer.push(b'\n');
            matched += 1;
        }
    }
    db.insert("cursor_billing", &buffer)?;
    println!("Checked {checked} Cursor agents, matched {matched} new bills");
    ensure!(errors == 0, "{errors} Cursor billing requests failed");
    Ok(())
}

pub(super) fn run(args: Args, home: &Path) -> Result<()> {
    let db = args.connection.connect(home)?;
    let path = args
        .api_key_file
        .unwrap_or_else(|| home.join(".config/chat-history/cursor-api-key"));
    loop {
        let result = (|| {
            let key = fs::read_to_string(&path)
                .wrap_err_with(|| format!("reading {}", path.display()))?;
            ensure!(!key.trim().is_empty(), "empty Cursor API key");
            sync(&db, key.trim(), "https://api.cursor.com")
        })();
        if !args.watch {
            return result;
        }
        if let Err(err) = result {
            eprintln!("Cursor billing: {err:#}");
        }
        thread::sleep(Duration::from_secs(3600));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{
        matchers::{header, method, path},
        Mock, MockServer, ResponseTemplate,
    };

    #[test]
    fn imports_only_uniquely_billed_turns() -> Result<()> {
        let runtime = current_thread_runtime()?;
        let server=runtime.block_on(async {
            let server=MockServer::start().await;
            Mock::given(method("GET")).and(path("/v1/agents/agent-test/usage")).and(header("authorization","Bearer example")).respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"runs":[
                {"usage":{"totalTokens":57,"inputTokens":27,"cacheReadTokens":21,"cacheWriteTokens":2,"outputTokens":7},"cost":{"rawCostCents":12.6,"chargedCents":3.2}},
                {"usage":{"totalTokens":62,"inputTokens":55,"cacheReadTokens":21,"cacheWriteTokens":2,"outputTokens":7}},
                {"usage":{"totalTokens":67,"inputTokens":60,"cacheReadTokens":21,"cacheWriteTokens":2,"outputTokens":7},"cost":{"rawCostCents":17,"chargedCents":4}}
            ]}))).expect(1).mount(&server).await;
            let mut rows=String::new();
            for (id,input) in [("a",50),("b",55),("c",60),("d",60)] {
                rows+=&serde_json::json!({"request_id":id,"agent":"agent-test","input_tokens":input,"output_tokens":7,"cache_read_tokens":21,"cache_write_tokens":2,"stored":false}).to_string();
                rows.push('\n');
            }
            Mock::given(method("POST")).respond_with(ResponseTemplate::new(200).set_body_string(rows)).mount(&server).await;
            server
        });
        let db = ClickHouse::new(&server.uri(), "chat", "x")?;
        sync(&db, "example", &server.uri())?;
        let requests = runtime.block_on(server.received_requests()).unwrap();
        assert_eq!(requests.len(), 3);
        let bill: serde_json::Value = serde_json::from_slice(&requests[2].body)?;
        assert_eq!(
            bill,
            serde_json::json!({"request_id":"a","raw_cents":12.6,"charged_cents":3.2})
        );
        Ok(())
    }
}
