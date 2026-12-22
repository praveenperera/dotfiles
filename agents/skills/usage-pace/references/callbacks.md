# Callbacks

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
