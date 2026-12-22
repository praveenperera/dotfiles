# Enforcement and cleanup

## What cloudlease enforces

Do not build your own watchdog, timer, or cleanup loop. These hold even if the coordinator, the agent, or the machine dies:

- **Heartbeat.** A machine renews its lease every 30 seconds, but only while it is useful: a job wrote output within `--stall-after`, jobs wait for it, or it owes events. cloudlease deletes a machine that has not joined when its boot grace ends, and one that misses renewals for 3 minutes.
- **Idle release.** After `--idle-limit` without work, the machine releases itself. On phoenixNAP and Latitude.sh, which bill every started hour, it first waits out its paid hour, to 10 minutes before the end, so a job that arrives then runs on it. It never starts a new hour or passes the pool's deadline for that. After the first hour it is not held while the provider's hour may have just turned (within the class's boot grace after each hour from create, 20 minutes on phoenixNAP), since cloudlease does not know exactly when billing started.
- **Hard deadline.** At the earlier of the pool's deadline and the class's `max_hours`, cloudlease deletes the machine, also through a ceiling tag on the resource.
- **Sweep.** Every 5 minutes, a cron sweep deletes any resource with the Worker's tag that no live lease claims.
- **Caps.** Machines per run, the per-run spend cap, and an hourly spend cap across runs. A create that would pass a cap is refused, and a run that reaches its spend cap releases its machines and alerts Praveen.

Never hold, ask for, or read a provider token or the cloudlease client token. Never create a cloud machine outside cloudlease (no `doctl`, provider APIs, or consoles), and never keep one alive from outside its lease. Never send plain tasks to a pool machine with `task run --machine`: the coordinator does not end them when the machine goes.

## Confirm that nothing is left

After the run, `homebased --json pool show <pool>` must show the pool `released` and every machine `released`. A machine released with a cloudlease reason (such as `idle`, `requested`, `hard_deadline`, `heartbeat_lapsed`) is one that cloudlease confirmed gone at the provider. A machine released with `lease_not_found` or `run_not_found` only means cloudlease no longer lists it, which proves nothing about the provider. Tell Praveen when that happens, when a machine stays `releasing` for more than about 10 minutes, or when the pool does not reach `released`. The operator checks in the runbook's "Watching it" section list every provider resource with the Worker's tag; you do not run them.

When a pool stops or ends with a code (`spend_cap_reached`, `run_ended`, `create_failed`, `deadline_too_far`, `unknown_class`, `invalid_request`), tell Praveen the code. These need a budget, stock, or Worker change, not a retry. [pools.md](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/pools.md) explains each one.
