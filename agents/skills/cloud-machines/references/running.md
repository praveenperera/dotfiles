# Run a pool

A homebased pool is a CI class whose machines cloudlease creates while the pool's jobs wait and deletes when they go idle, stall, or reach the pool's deadline. cloudlease alone holds the provider tokens and decides whether a machine exists. Pool mechanics are in the `homebased` skill's [pools.md](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/pools.md).

On the coordinator:

```sh
homebased --json pool create afv --machine-class aws-16c --max 8 --deadline 5h \
  --spend-cap 18 --min-free-disk 80 --idle-limit 3m --env-file ~/.config/afv/pool.env
job="$(uuidgen)"   # keep it; a retry after a lost response reuses it
homebased --json ci run --class afv --job-id "$job" --git --kill-after 3h -- ./clean_scroll.sh PHerc-0172
homebased --json pool show afv
```

| Flag | How to set it |
| --- | --- |
| `--machine-class` | The class you chose, as named in the Worker config |
| `--max` | Most machines at once, 1 to 64. From the cost step; never above the account limit or the Worker's machines-per-run cap |
| `--deadline` | Expected wall time + boot grace + margin. At most 24h, and the Worker refuses one past its hours-per-run cap. No machine outlives its class's `max_hours` either |
| `--spend-cap` | US dollars, about 1.25x the estimate. On an hourly provider, at least `--max` x paid hours x price, since each hour bills when it starts; cloudlease can also overshoot by up to one hour per hourly machine. A value above the Worker's per-run cap ends the pool with `invalid_request` |
| `--slots` | Jobs per machine (default 1). Fit them to the machine's cores, memory, and disk |
| `--idle-limit` | How long a machine without work waits before it releases itself (default 10m). Idle time is paid, so use 2m to 3m when every job is submitted at create. On an hourly provider an idle machine also stays, still taking jobs, until 10 minutes before its paid hour ends, as cloudlease names it, so a short idle limit costs nothing there; a long one can still carry a machine into one more paid hour |
| `--stall-after` | Longer than the longest silence of a healthy job (default 30m). A job that writes no output for this long loses its machine about 3 minutes later. Make jobs print progress |
| `--min-free-disk` | The peak disk of one job, in GiB, within what the class has free after boot (default 1) |
| `--env-file` | `NAME=value` secrets, such as an upload token, in a 0600 file on the coordinator. Never put a secret on a job's command line or in the repository |

Jobs:

- Submit one `ci run --class <pool>` per unit of work, all at once. The coordinator asks for machines while jobs wait, up to `--max`. Do not write a dispatcher.
- Give each job a `--job-id` that you generate once and record before you submit. If a submit gets no answer, send it again with the same id. A new id queues the work again, and you pay for it twice.
- A new machine is a fresh Ubuntu with only homebased on it. Run with `--git` from a pushed commit (or `--repo` with `--commit`), and install what the job needs in the job or in a setup script it calls.
- Since homebased v0.38.0, private repositories work too: the coordinator fetches the commit at submit with its own git credentials, and the machine, which never gets a credential, checks it out from a one-commit bundle it downloads over the link. The checkout is shallow (one commit, no tags). A commit the coordinator cannot fetch (`commit_unavailable`), one with submodules (`submodules_unsupported`), or a bundle over 2 GiB (`bundle_too_large`) is refused at submit, before any machine is created. Before v0.38.0 the machine fetched the commit itself, so only public repositories worked; check `homebased version` on the coordinator if it may be older.
- Set `--kill-after` to the longest job plus a margin. A job runs only on a machine that will outlive its `--kill-after`, so it must fit in the deadline minus the class's boot grace, and in the class's `max_hours` minus boot. Otherwise the job is refused with `pool_deadline_too_close`. Until the pool's first lease names the grace, homebased assumes 8 minutes, so on phoenixNAP (20 minutes), queued GCP Flex-start (`gcp-l4-flex`, 18 minutes), and Latitude.sh (15 minutes) give `--deadline` that much slack past `--kill-after`, or an early job a new machine cannot reach in time waits for a running machine's slot or fails with `pool_deadline_too_close`. A machine that has not joined by the end of its grace is deleted by cloudlease and its slot freed.
- **A job must upload its outputs, and check the upload, before it exits.** A deleted machine takes its local files and the job's log with it.
- **Make every job safe to rerun.** An interrupted job runs again on its own (see [AWS spot](choosing.md)), after its first run may have uploaded part of its output. So name each output after the job's input, upload it whole (write and then rename, or put the object in one call), and skip work whose output already exists. A job that saves checkpoints off the machine as it goes can resume from the last one. For jobs that cannot be rerun, create the pool with `--job-retries 0`. Any other lost machine (`heartbeat_lapsed`, `hard_deadline`) still ends its job `JOB_FAILED` with `machine_released`; fix the cause and resubmit.
- Wait with `homebased wait --next <job ids>` for runs under an hour. A longer run is long work: run it from a child thread that sleeps with `homebased wait --long <job ids>` (see [long waits](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/t3.md#sleeping-on-long-work)). One wait takes at most 16 ids, so for more jobs, start one wait for each group of 16.
- When every job has its final event, run `homebased --json pool release <pool>`. That saves the idle tail. Never release while jobs run: release deletes every machine at once.
