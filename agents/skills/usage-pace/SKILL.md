---
name: usage-pace
description: Read AI account limits and pace, or wake this agent when Codex, Claude or Gemini usage meets a condition.
---

# Usage and pace

Run `cmd usage accounts --json` for the latest Lookout snapshot. Filter with
`--provider codex` or `--account <key>`. Use the exact account key from the result.
The bare `cmd usage` command reads local profiles.

Only a window with `status: live` has pace. Positive means ahead. Negative means
below. The unit is percentage points. Check `errors` before you compare accounts.
The weekly provider total uses plan weights and each account's own reset time.
A missing total means that a comparison is unavailable. Times are Unix seconds.
Report times in US Central time with AM or PM.

Check `cmd usage status --json` for a running service on this machine. Register a
subscription and end the turn. The service saves it and homebased wakes this thread.

```sh
cmd usage subscribe --account "$account" --jq '.current.weekly.pace < -5' --notify-self --message 'Resume the experiments.' --json
cmd usage subscribe --account "$account" --jq '.previous.weekly.pace > 0 and .current.weekly.pace <= 0' --notify-self --json
cmd usage subscriptions --json
cmd usage unsubscribe "$id"
```

With `--account`, jq gets one account in `.current` and its prior reading in
`.previous`. The service skips checks without live weekly pace. A previous
window is null on the first reading, after a stale reading or reset, or when
the samples are more than 150 seconds apart. Guard optional values with
`type` because jq considers null less than any number.

```sh
cmd usage subscribe --account "$account" --jq '(.current.five_hour.pace | type) == "number" and .current.five_hour.pace < -5' --notify-self
```

Without `--account`, jq receives snapshots like `cmd usage accounts --json`.
Use `--provider` to filter them. Check source errors, account counts and live
status before comparing accounts. Match previous accounts by ID, not position.

```sh
cmd usage subscribe --provider codex --jq '.current | (.errors == {}) and (.accounts | length == 2 and all(.[]; .weekly.status == "live" and .weekly.pace < 0))' --notify-self
```

Return exactly one boolean. The CLI checks syntax before saving. A runtime
error, a timeout after two seconds, or any other output leaves the alert
active. Check `cmd usage subscriptions --json` for errors. Conditions fire
once by default. Use `--repeat` to rearm after a false result. `--ttl` and
`--cooldown` take seconds. A match during cooldown can fire if still true
when cooldown ends. Use `--callback` instead of `--notify-self` to run a
script on a match.

For custom rules use `cmd usage subscribe --callback ./check --ttl 86400 --json`.
The executable runs in the registration directory. It receives a JSON object on
stdin with id, subscription, previous and current. Each snapshot has at, accounts,
providers and errors. The first previous value can be null. Without a condition,
the callback runs each scan until expiry or cancellation. Add `--once` for one scan.
Use a durable path if the watch will run for several days.

The script inherits the registering agent's session identifiers. To wake the agent,
run the following with the event ID and the snapshot time plus one second in RFC 3339.
Keep both values stable for retries.

```sh
homebased message send --self --at "$due" --message-id "$event_id" --message "$message"
```

Exit zero after handling or ignoring a reading. Failure or a 45-second timeout
retries the same event on the next scan. Use the event ID to avoid duplicate work.
A pending event blocks newer readings for that subscription. Check the subscription
list for delivery errors. Cancel watches you no longer need.
