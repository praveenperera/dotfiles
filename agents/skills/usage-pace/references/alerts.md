# Alerts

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
