---
name: usage-pace
description: Check Codex, Claude or Gemini usage and pace, or wake this agent when a condition is met.
---

# Usage and pace

Run `cmd usage accounts --json`. Filter by `--provider codex` or `--account <id>`.
Use the exact account ID. Only live windows have pace, in percentage points.
Positive means ahead of pace. Negative means behind. Weekly provider totals
use plan weights and individual reset times. Check `errors` and missing totals.
Convert Unix seconds to US Central time with AM or PM.

## Wake this thread

Check `cmd usage status --json` for a running local service. Choose one alert,
save its ID and end the turn. Homebased wakes the thread on a match.

```sh
cmd usage subscribe --account "$account" --jq '.current.weekly.pace < -5' --notify-self --message 'Resume the experiments.' --json
cmd usage subscribe --account "$account" --jq '.previous.weekly.pace > 0 and .current.weekly.pace <= 0' --notify-self --json
cmd usage subscriptions --json
cmd usage unsubscribe "$id"
```

Return one boolean within two seconds. Check the subscription list for errors.
Alerts fire once. `--repeat` rearms after false. `--ttl` and `--cooldown` take seconds.

With `--account`, jq gets one account per reading. Checks require live weekly
pace. A previous window can be null on the first scan, after a reset or stale data, or after a gap over
150 seconds. Guard optional numbers because jq treats null as less than zero.

```jq
(.current.five_hour.pace | type) == "number" and .current.five_hour.pace < -5
```

Without `--account`, jq gets snapshots. Match accounts by ID. For two Codex accounts:

```sh
cmd usage subscribe --provider codex --jq '.current | (.errors == {}) and (.accounts | length == 2 and all(.[]; .weekly.status == "live" and .weekly.pace < 0))' --notify-self
```

## Run a callback

Use `--callback ./check` instead of `--notify-self`. Omit `--jq` to run every
scan until expiry or cancellation. Add `--once` for one scan.

The executable runs in the registration directory with the agent's session IDs.
It reads JSON from stdin with `id`, `subscription`, `previous` and `current`.
Both readings are snapshots, even with `--account`. The first previous snapshot
can be null.

To wake this agent, reuse the event ID and `current.at + 1` in RFC 3339 on retries.

```sh
homebased message send --self --at "$due" --message-id "$event_id" --message "$message"
```

Exit zero to accept or skip the event. Failure or a 45-second timeout retries
the same event next scan and blocks new readings until delivery succeeds.
