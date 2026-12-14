# AI usage service

See the [agent guide](../agents/skills/usage-pace/SKILL.md) for queries, conditions and callbacks.

Install jq on each agent machine and put it on the service PATH. Use `--jq`
with a single boolean filter for notifications or conditional callbacks.
Callbacks without a filter and the Lookout publisher do not need jq.

Run one local service per machine that needs alerts. Homebased starts it from
`~/.config/homebased/config.toml`.

```toml
[services.usage]
command = ["~/.local/bin/cmd", "usage", "daemon", "--agy"]
```

The optional agy collector imports local conversations. It also reads Gemini limits
when the local T3 provider has a login. Use `--agy=import-only` on the Mac to keep
Gemini polling on Forge. The service scans Lookout every minute.
Set `CMD_USAGE_URL` to change the Lookout origin. Subscriptions and pending events
share one atomic file in `$XDG_STATE_HOME/cmd/usage` or `~/.local/state/cmd/usage`.
They stay on the submitting machine. No open connection to the submitting agent is required.

On Lookout, run the publisher role with `cmd usage daemon --publish /data --queries /queries`.
The homelab stack supplies SQL, `CLICKHOUSE_LOOKOUT_PASSWORD`, `CLICKHOUSE_URL`
and the dashboard directory. Set `CLIPROXY_URL` to change the proxy origin.
Use `--once` for a single refresh. The publisher keeps the last good history files
when a source fails. The separate pace snapshot lists source errors and omits
unavailable accounts. Agent queries reject snapshots older than 150 seconds.
Readings older than 30 minutes are stale. Speed uses priced calls over 15 minutes
and two hours, expressed as multiples of steady use. Projected usage assumes the
two-hour speed continues until reset. Missing speed or projection means that data
is insufficient for an estimate.
