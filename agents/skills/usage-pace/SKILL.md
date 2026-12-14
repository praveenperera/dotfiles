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
cmd usage subscribe --account "$account" --when 'weekly.pace < -5' --notify-self --message 'Resume the experiments.' --json
cmd usage subscribe --account "$account" --when 'weekly.pace crosses_below 0' --notify-self --json
cmd usage subscriptions --json
cmd usage unsubscribe "$id"
```

Use weekly.pace or five_hour.pace with <, <=, >, >=, crosses_below or crosses_above.
Separate the three parts with spaces. A level can fire on the first scan. A downward
crossing needs a positive difference followed by zero or a negative difference in
the same window. One failed fetch can bridge two live readings up to 150 seconds apart. A stale reading or reset breaks the sequence. Conditions fire once unless you specify
`--repeat`. A repeat needs the condition to clear first. `--ttl` and `--cooldown`
take seconds. Crossings during a cooldown are skipped.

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
