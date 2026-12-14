//! Account readings from Lookout, with seconds since the Unix epoch and percentage points

use std::collections::BTreeMap;
use std::time::Duration;

use eyre::{ensure, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};

pub(super) const WEEK: i64 = 604800;
const FIVE_HOURS: i64 = 18000;
const STALE: i64 = 1800;

#[derive(Deserialize)]
pub(super) struct History {
    enabled: Option<bool>,
    credentials: Vec<Credential>,
}
#[derive(Deserialize)]
struct Credential {
    auth_id: String,
    provider: String,
    quota_weight: Option<f64>,
    windows: Vec<Window>,
}
#[derive(Deserialize)]
struct Window {
    period_seconds: i64,
    model: Option<String>,
    points: Vec<Point>,
}
#[derive(Deserialize)]
struct Point {
    t: i64,
    remaining: f64,
    reset_at: i64,
}

#[derive(Deserialize)]
pub(super) struct Recent {
    at: i64,
    uploaded: i64,
    rates: Vec<Rate>,
    spend: Vec<Spend>,
}
#[derive(Deserialize)]
struct Rate {
    auth_id: String,
    cost: f64,
    points: f64,
}
#[derive(Deserialize)]
struct Spend {
    auth_id: String,
    t: i64,
    cost: f64,
    #[serde(default)]
    unpriced: u64,
}

impl Recent {
    fn speed(&self, id: &str, now: i64, span: i64) -> Option<f64> {
        if !(0..=300).contains(&(now - self.at)) || !(0..=300).contains(&(now - self.uploaded)) {
            return None;
        }
        let rate = self
            .rates
            .iter()
            .find(|r| r.auth_id == id && r.cost > 0. && r.points > 0.)?;
        let mut cost = 0.;
        for minute in self
            .spend
            .iter()
            .filter(|s| s.auth_id == id && (self.at - span..self.at).contains(&s.t))
        {
            if minute.unpriced != 0 {
                return None;
            }
            cost += minute.cost;
        }
        Some(cost * rate.points / rate.cost * WEEK as f64 / span as f64 / 100.)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case")]
pub(super) enum Reading {
    Live {
        observed_at: i64,
        reset_at: i64,
        used: f64,
        pace: f64,
        speed_15m: Option<f64>,
        speed_2h: Option<f64>,
        projected_used: Option<f64>,
    },
    Stale {
        observed_at: i64,
    },
    NoReset {
        observed_at: i64,
        used: f64,
    },
    Reset {
        observed_at: i64,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub(super) struct Account {
    pub id: String,
    pub provider: String,
    pub weight: f64,
    pub weekly: Option<Reading>,
    pub five_hour: Option<Reading>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub(super) struct Snapshot {
    pub providers: BTreeMap<String, Provider>,
    pub at: i64,
    pub accounts: Vec<Account>,
    pub errors: BTreeMap<String, String>,
}

impl History {
    pub(super) fn available(&self) -> bool {
        self.enabled != Some(false) && !self.credentials.is_empty()
    }
    fn accounts(
        self,
        now: i64,
        recent: Option<&Recent>,
        errors: &mut BTreeMap<String, String>,
    ) -> Result<Vec<Account>> {
        ensure!(self.available(), "no quota history");
        let mut accounts = BTreeMap::new();
        for credential in self.credentials {
            let provider = credential.provider.to_ascii_lowercase();
            match credential.account(now, recent) {
                Ok(account) => {
                    let id = account.id.clone();
                    let entry = accounts.entry(id.clone()).or_insert_with(Vec::new);
                    entry.push(account);
                    if entry.len() > 1 {
                        errors.insert(provider, format!("ambiguous account {id}"));
                    }
                }
                Err(e) => {
                    errors.insert(provider, format!("{e:#}"));
                }
            }
        }
        Ok(accounts
            .into_values()
            .filter_map(|mut group| if group.len() == 1 { group.pop() } else { None })
            .collect())
    }
}

impl Credential {
    fn account(self, now: i64, recent: Option<&Recent>) -> Result<Account> {
        let c = self;
        let provider = c.provider.to_ascii_lowercase();
        let mut parts = c.auth_id.split('-');
        let prefix = parts.next().unwrap_or_default();
        let key = parts.next().unwrap_or_default();
        ensure!(
            prefix == provider && !key.is_empty() && key.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid account key"
        );
        let id = format!("{provider}-{key}");

        let weight = c.quota_weight.unwrap_or(1.);
        ensure!(weight > 0., "invalid account weight");
        let mut account = Account {
            id,
            provider,
            weight,
            weekly: None,
            five_hour: None,
        };
        // history keeps windows retired by a plan change
        let latest = c
            .windows
            .iter()
            .filter(|w| w.period_seconds > 0)
            .flat_map(|w| &w.points)
            .map(|p| p.t)
            .max()
            .unwrap_or_default();
        for window in c.windows {
            if window.model.is_some_and(|m| !m.is_empty()) {
                continue;
            }
            let period = window.period_seconds;
            let slot = match period {
                WEEK => &mut account.weekly,
                FIVE_HOURS => &mut account.five_hour,
                _ => continue,
            };
            let Some(p) = window.points.iter().max_by_key(|p| p.t) else {
                continue;
            };
            let observed_at = p.t;
            if latest.saturating_sub(observed_at) > STALE {
                continue;
            }
            ensure!(
                (0.0..=100.).contains(&p.remaining)
                    && (1..=now + 60).contains(&p.t)
                    && p.reset_at >= 0,
                "invalid reading for {}",
                account.id
            );
            let used = ((100. - p.remaining) * 100.).round() / 100.;
            let reset_at = p.reset_at;
            let reading = if now - p.t > STALE {
                Reading::Stale { observed_at }
            } else if reset_at == 0 {
                Reading::NoReset { observed_at, used }
            } else if reset_at <= now {
                Reading::Reset { observed_at }
            } else {
                let ideal =
                    100. * (period - (reset_at - now)).clamp(0, period) as f64 / period as f64;
                let speed = |span| {
                    recent
                        .filter(|_| period == WEEK)
                        .and_then(|data| data.speed(&c.auth_id, now, span))
                };
                let speed_2h = speed(7200);
                Reading::Live {
                    observed_at,
                    reset_at,
                    used,
                    pace: used - ideal,
                    speed_15m: speed(900),
                    speed_2h,
                    projected_used: speed_2h.map(|s| used + s * (100. - ideal)),
                }
            };
            ensure!(
                slot.replace(reading).is_none(),
                "duplicate limit for {}",
                account.id
            );
        }
        Ok(account)
    }
}

pub(super) fn snapshot(
    proxy: Result<History>,
    gemini: Result<History>,
    recent: Result<Recent>,
) -> Snapshot {
    let mut snapshot = Snapshot {
        at: chrono::Utc::now().timestamp(),
        ..Default::default()
    };
    if let Err(e) = &recent {
        snapshot.errors.insert("speed".into(), e.to_string());
    }
    for (source, result) in [("proxy", proxy), ("gemini", gemini)] {
        match result
            .and_then(|h| h.accounts(snapshot.at, recent.as_ref().ok(), &mut snapshot.errors))
        {
            Ok(accounts) => snapshot.accounts.extend(accounts),
            Err(e) => {
                snapshot.errors.insert(source.into(), format!("{e:#}"));
            }
        }
    }
    snapshot.accounts.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot.summarize();
    snapshot
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Provider {
    pub accounts: usize,
    pub weekly: Option<Totals>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Totals {
    pub used: f64,
    pub pace: f64,
}

impl Snapshot {
    pub(super) fn summarize(&mut self) {
        self.providers.clear();
        for account in &self.accounts {
            self.providers
                .entry(account.provider.clone())
                .or_insert(Provider {
                    accounts: 0,
                    weekly: None,
                })
                .accounts += 1;
        }
        for (name, provider) in &mut self.providers {
            if self.errors.contains_key(name) {
                continue;
            }
            // each account accrues its own allowance until its own reset
            let weighted = self
                .accounts
                .iter()
                .filter(|a| a.provider == *name)
                .try_fold((0., 0., 0.), |(used, ideal, total), a| {
                    let (u, i) = match a.weekly.as_ref()? {
                        Reading::Live { used, pace, .. } => (*used, *used - *pace),
                        Reading::NoReset { used: 0., .. } | Reading::Reset { .. } => (0., 0.),
                        _ => return None,
                    };
                    Some((used + u * a.weight, ideal + i * a.weight, total + a.weight))
                });
            if let Some((used, ideal, total)) = weighted {
                let used = (100. * used / total).round() / 100.;
                if self
                    .accounts
                    .iter()
                    .any(|a| a.provider == *name && matches!(a.weekly, Some(Reading::Live { .. })))
                {
                    provider.weekly = Some(Totals {
                        used,
                        pace: used - ideal / total,
                    });
                }
            }
        }
    }
}

pub(super) async fn fetch(base: &str) -> Result<Snapshot> {
    let response = Client::builder()
        .timeout(Duration::from_secs(12))
        .build()?
        .get(format!("{base}/usage/pace.json"))
        .send()
        .await?
        .error_for_status()?;
    let mut snapshot: Snapshot = serde_json::from_value(response.json().await?)?;
    let now = chrono::Utc::now().timestamp();

    ensure!(
        (-30..=150).contains(&(now - snapshot.at)),
        "Lookout stopped publishing pace"
    );
    for account in &mut snapshot.accounts {
        for reading in [&mut account.weekly, &mut account.five_hour]
            .into_iter()
            .flatten()
        {
            if let Reading::Live {
                observed_at,
                reset_at,
                used,
                pace,
                ..
            } = reading
            {
                ensure!(
                    (-60..=STALE).contains(&(snapshot.at - *observed_at))
                        && *reset_at > snapshot.at
                        && (0.0..=100.).contains(used)
                        && (-100.0..=100.).contains(pace),
                    "invalid pace snapshot"
                );
                if *reset_at <= now {
                    *reading = Reading::Reset {
                        observed_at: *observed_at,
                    };
                } else if now - *observed_at > STALE {
                    *reading = Reading::Stale {
                        observed_at: *observed_at,
                    };
                }
            }
        }
    }
    snapshot.summarize();
    Ok(snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn weighted_pace_uses_active_windows_and_separate_reset_times() {
        let now = 1_800_000_000;
        let window = |t, remaining, reset| json!({"period_seconds":WEEK,"points":[{"t":t,"remaining":remaining,"reset_at":reset}]});
        let mut scoped = window(now, 0, now + WEEK);
        scoped["model"] = json!("limited");
        let history:History=serde_json::from_value(json!({"credentials":[
            {"auth_id":"codex-aaaa-example","provider":"codex","quota_weight":3,
             "windows":[window(now-7200,0,now+WEEK),window(now,60,now+WEEK/2),scoped]},
            {"auth_id":"codex-bbbb-example","provider":"codex","windows":[window(now,80,now+3*WEEK/4)]}
        ]})).unwrap();
        let mut s = Snapshot {
            accounts: history.accounts(now, None, &mut BTreeMap::new()).unwrap(),
            at: now,
            ..Default::default()
        };
        s.summarize();
        let combined = s.providers["codex"].weekly.as_ref().unwrap();
        assert_eq!((combined.used, combined.pace), (35., -8.75));
        s.accounts[1].weekly = Some(Reading::Stale {
            observed_at: now - 1900,
        });
        s.summarize();
        assert!(s.providers["codex"].weekly.is_none());
    }
}
