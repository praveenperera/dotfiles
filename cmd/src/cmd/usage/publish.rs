//! Lookout's publisher role keeps each last good file until its replacement is complete

use super::readings::{self, History, Recent};
use chrono::Utc;
use eyre::{ensure, Result, WrapErr};
use reqwest::{Client, RequestBuilder};
use serde_json::Value;
use std::{env, fs, io::Write, os::unix::fs::PermissionsExt, path::Path, time::Duration};
use tempfile::NamedTempFile;

async fn publish<T>(
    request: RequestBuilder,
    dir: &Path,
    name: &str,
    parse: impl FnOnce(&[u8]) -> Result<T>,
) -> Result<T> {
    let mut response = request.send().await?.error_for_status()?;
    let limit = if name == "quota" { 8 << 20 } else { 4 << 20 };
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(bytes.len() + chunk.len() <= limit, "oversize response");
        bytes.extend_from_slice(&chunk);
    }
    let parsed = parse(&bytes)?;
    save(dir, name, &bytes)?;
    Ok(parsed)
}

fn save(dir: &Path, name: &str, bytes: &[u8]) -> Result<()> {
    let mut tmp = NamedTempFile::new_in(dir)?;
    tmp.write_all(bytes)?;
    tmp.as_file()
        .set_permissions(fs::Permissions::from_mode(0o644))?;
    tmp.persist(dir.join(format!("{name}.json")))?;
    Ok(())
}

pub(super) async fn run(dir: &Path, queries: &Path, once: bool) -> Result<()> {
    let db = env::var("CLICKHOUSE_URL").unwrap_or_else(|_| "http://192.168.1.30:8123".into());
    let password = env::var("CLICKHOUSE_LOOKOUT_PASSWORD")?;
    let proxy =
        env::var("CLIPROXY_URL").unwrap_or_else(|_| "https://cliproxy.camel-scylla.ts.net".into());
    let client = Client::builder().timeout(Duration::from_secs(40)).build()?;
    let mut timer = tokio::time::interval(Duration::from_secs(60));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut pass = 0;
    loop {
        timer.tick().await;
        let slow = pass == 0;
        let sql = |query: &str| -> Result<RequestBuilder> {
            let body = fs::read_to_string(queries.join(format!("{query}.sql")))
                .wrap_err_with(|| format!("reading {query}"))?;
            Ok(client
                .post(&db)
                .basic_auth("lookout", Some(&password))
                .body(body))
        };
        let since = Utc::now().timestamp() - 30 * 86400;
        let history = client
            .get(format!("{proxy}/v8/management/quota/history?since={since}"))
            .bearer_auth("local");
        let chart = |name: &'static str, query: &str, field: &'static str| {
            let request = slow.then(|| sql(query));
            async move {
                if let Some(request) = request {
                    publish(request?, dir, name, |bytes| {
                        let data: Value = serde_json::from_slice(bytes)?;
                        ensure!(
                            data["at"].is_number() && data[field].is_array(),
                            "invalid {name} response"
                        );
                        Ok(())
                    })
                    .await?;
                }
                Ok::<_, eyre::Report>(())
            }
        };
        let (quota, gemini, recent, storage, halfhours) = tokio::join!(
            publish(history, dir, "quota", |bytes| {
                let history: History = serde_json::from_slice(bytes)?;
                ensure!(history.available(), "empty quota history");
                Ok(history)
            }),
            async {
                publish(sql("gemini")?, dir, "gemini", |b| {
                    Ok(serde_json::from_slice::<History>(b)?)
                })
                .await
            },
            async {
                publish(sql("recent")?, dir, "recent", |b| {
                    Ok(serde_json::from_slice::<Recent>(b)?)
                })
                .await
            },
            chart("clickhouse", "storage", "tables"),
            chart("halfhours", "halfhours", "slots")
        );
        let snapshot = readings::snapshot(quota, gemini, recent);
        save(dir, "pace", &serde_json::to_vec(&snapshot)?)?;
        for (name, e) in &snapshot.errors {
            eprintln!("{name}: {e}");
        }
        for error in [&storage, &halfhours]
            .into_iter()
            .filter_map(|r| r.as_ref().err())
        {
            eprintln!("chart: {error:#}");
        }
        if once {
            storage?;
            halfhours?;
            ensure!(snapshot.errors.is_empty(), "incomplete dashboard refresh");
            return Ok(());
        }
        fs::write(env::temp_dir().join("heartbeat"), b"")?;
        pass = (pass + 1) % 5;
    }
}
