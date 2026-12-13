---
name: cloud-machines
description: Run CPU batch jobs on temporary cloud machines via homebased pools and cloudlease when Fleet machines cannot finish by the deadline.
disable-model-invocation: true
---

# Cloud machines

A homebased pool is a CI class whose machines cloudlease creates while the pool's jobs wait and deletes when they go idle, stall, or reach the pool's deadline. cloudlease alone holds the provider tokens and decides whether a machine exists, so the work is: decide that the Fleet is not enough, pick the cheapest safe class, get approval, create the pool, submit one job per unit of work, and confirm afterwards that every machine is gone.

The mechanics of pools are in the `homebased` skill's [pools.md](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/pools.md). This skill adds when to use them, how to choose, and the limits that cost money.

## Requires

- homebased with `homebased pool` (from avencera/homebased#25). If `homebased pool list` is an unknown command, stop and say so.
- The pool coordinator: the daemon with `[pools]` and `[fleet.iroh]` config, `forge` today (replaced retired `code`). Run `pool` commands and submit pool jobs there; only it reaches pool machines.
- The installed `homebased` skill has `references/pools.md`, which ships with pools.
- A machine class in the deployed cloudlease machines Worker that fits the run, and Worker caps that allow it. **Always check `~/code/cloudlease/apps/machines/wrangler.jsonc` and `curl -s https://cloudlease-machines.avencera.workers.dev/v1/health` for live classes, caps, and enabled providers** before sizing or quoting a run (the `version` field names the deployed commit). See [Classes and caps](references/providers.md#classes-and-caps). Adding a class or raising a cap is an operator change by the runbook, with its own approval.

## When to use

1. GPU work prefers the homebased GPU queue on the Fleet (`forge`) first. Only use rented cloudlease GPU classes (`gcp-l4-spot`, `gcp-l4-flex`) when the Fleet is not enough and Praveen explicitly approves.
2. Builds and test suites go to the Fleet's CI classes (`homebased ci run --class rust|android|xcode|sim`), not to a pool.
3. CPU batch work runs on the Fleet when it can finish there by its deadline: `forge` costs nothing. Estimate its wall time on `forge` from one timed unit and the memory it can have (the `fleet` skill). For the afv-clean reference run, retired `code` needed about 22 hours while GPU jobs shared it and about 11 hours without them.
4. Use a pool only when the Fleet cannot finish in time, or Praveen asks for one. Say which in the approval request.

## Size a pool or GitHub Actions runner

Start with the smallest class that fits the work, RAM, disk, bandwidth and deadline. Size each job or shard separately. A serial step gets little benefit from 64 CPUs. For a larger class, give the reason, such as a faster timed run on the same input or a memory limit.

For an optional CPU check during typical work, use [Cloudlease 0.3.1 or later](https://github.com/avencera/cloudlease/blob/master/crates/cloudlease-cli/README.md#check-cpu-use-during-a-job) on the Linux machine that runs the work. In a pool, put the check inside the job. A separate job can land on a different machine.

In GitHub Actions, run the check alongside the build in the same step. On a Cloudlease runner that already permits passwordless sudo and has a verified, root-owned Cloudlease 0.3.1 or later installed, replace only the first line below with `sudo -n /usr/local/bin/cloudlease cpu --seconds 30 >&2 &`. This lets the sampler read the lease and save automatically. The CLI never invokes sudo. Never run the build or a binary from the checkout as root. Leave lease permissions unchanged.

```sh
cloudlease cpu --seconds 30 >&2 &
sampler=$!
status=0
./run-batch.sh || status=$?
wait "$sampler" || true
exit "$status"
```

- The report covers the whole host. Check other jobs and thread limits. Repeat during the busiest phase if the window included setup or idle time.
- If 90% of samples use 8 CPUs or fewer on a 64-CPU host, try a smaller class or fit more independent jobs with `--slots`. Allow for peak RAM and disk per job. If a smaller host stays busy, compare time and total cost on the same input before moving up.
- If the sampler can read the Cloudlease lease file, it automatically tries to save the summary. Without a lease file, the check stays local. Use `--no-save` for local results only. With `--save`, an unconfirmed save makes the sampler exit with an error. The example returns the job exit status.
- Look for `Saved for lease <id>` to confirm storage. After machine release, run `cloudlease machines runs --all --since 7d` on a configured host. Match the lease ID under `Saved host CPU checks`. Each run keeps its latest 200 checks.

## Ask Praveen first

Creating a pool creates billable machines. Before `pool create`, get Praveen's approval for: the class, `--max`, `--deadline`, `--spend-cap`, your effective-cost estimate, the worst case, and the expected wall time. On an hourly provider the worst case is the spend cap plus one hour per machine, because the hour that crosses the cap bills when it starts. Skip the request only when he already approved this run with these limits or looser ones; a higher limit is a new request.

- In a root thread, ask in the turn's final message and end the turn.
- In a child thread, send the request to the parent with `homebased message send --machine <machine> --thread <parent thread> --message "<request>"`, or report `blocked`; the root asks Praveen.
- In a worker, report `blocked` with the request in the notes. `waiting` needs a task or job to wait on, and nothing exists yet.
- When the run is time-bound and Praveen may be away, also send one line with `homebased notify test --message "<request>"`. It is homebased's only ntfy send command today and adds the machine name.

Do not create anything while you wait. A Worker change (new class, higher caps, redeploy) also needs approval, and follows `~/code/private-workbench/ops/cloudlease/machines-deploy.md`.

## Choose the provider and class

Compare effective cost, not list price. Each provider rounds billing differently, so the same work can cost twice as much on more machines. The formula, the provider facts, and a worked example are in [providers.md](references/providers.md).

1. **Measure the work.** Time one typical unit on `forge` or on one machine. Write down: number of jobs, work per job, peak disk and memory per job, data uploaded, and the deadline.
2. **List the candidates.** Check `~/code/cloudlease/apps/machines/wrangler.jsonc` and `curl -s https://cloudlease-machines.avencera.workers.dev/v1/health` (do not rely on the snapshot in `providers.md` alone). Use only classes in the deployed Worker config whose provider is enabled on `/v1/health` and not marked `needs_raised_cap`, and stay within its caps: machines per run, hours per run, the class's `max_hours`, dollars per run, and dollars per hour across runs.
3. **Check the account limits and stock.** The tables in providers.md show each provider's account limit and the stock last seen. A class with no stock fails its create, and that failure bills nothing on phoenixNAP or Latitude.sh, but the pool stops after three failed creates in a row.
4. **Cost each candidate.** For each machine, billed time = boot + work + `--idle-limit`, rounded up to the provider's billing increment, with its minimum. Add egress (below). On hourly providers, choose the machine count so each machine's work fills its paid hours, and remember that the idle limit can push a machine into one more hour.
5. **Pick** the cheapest candidate that meets the deadline within the limits. If two are within about 20%, take the per-second provider: a retry or a failed machine costs less there.
6. **Size the caps** from the estimate (see the flags below), then ask for approval.

**Bandwidth decides AWS spot against the rest.** Inbound is free everywhere, and S3 reads/writes in the same region (`us-east-1`, including the Vesuvius open-data bucket) are free because cloudlease's AWS VPC has no NAT gateway. For outbound data leaving AWS:

- **Free monthly egress is up to 1.1 TB/month** across the AWS Organization (not per account): **100 GB/month** direct from EC2/S3 to the internet, plus **1 TB/month** pulled over HTTPS via **Amazon CloudFront** (Pay-As-You-Go always-free tier, with 10M HTTP/HTTPS requests; avoid CloudFront's $0 flat-rate plan, which caps at 100 GB). S3 → CloudFront transfer is $0, so a run that stages outputs to a same-region S3 bucket and pulls them back via CloudFront (e.g. to `forge`, then uploads elsewhere if needed) pays $0 egress up to 1 TB/month (plus negligible S3 temporary storage and request fees). Single CloudFront objects are capped at 30 GB, so split larger outputs.
- **No Bandwidth Alliance.** AWS is not in Cloudflare's Bandwidth Alliance; putting Cloudflare in front of S3 still pays standard AWS egress ($0.09/GB) on every cache miss / origin pull.
- **Direct uploads above free headroom.** When jobs must upload directly from EC2 to an external host (such as Hugging Face) or exceed the monthly free allowance, estimate paid GB uploaded per historical `c-16` benchmark hour of work (paid GB out ÷ total `c-16`-hours). Under about 1 GB, AWS spot is cheapest; over about 3 GB, use phoenixNAP if available; in between, compare the totals.

AWS spot runs through the Worker's requirement-based classes (`aws-{2..192}c*` and `aws-*-nvme*`, any-arch and `-x86`, including `aws-64c-nvme-x86` and `aws-96c-nvme-100g-x86`), launched via EC2 CreateFleet (`price-capacity-optimized`) in `us-east-1` zones `1f`, `1b`, and `1d`. Live caps as of 2026-12-10 are `$12/run`, `$6/h`, `2 machines`, and `2 hr` (admitting up to `aws-96c-nvme*`; the four `aws-192c*` classes require a cap raise, and always re-check `wrangler.jsonc` + `/v1/health`). The `us-east-1` Standard Spot quota (`L-34B43A08`, last checked 2026-11-30) is 256 vCPUs — enough for e.g. two 96-vCPU machines or 16 machines of 16 vCPUs with no headroom. Include spot interruption in any estimate: an interrupted machine in its first hour is not charged, and a later loss costs the hours it ran plus the rerun delay. What happens to its job depends on the coordinator's release; check with `homebased pool create --help`:

- **With `--job-retries`:** the coordinator queues an interrupted machine's job again on another machine, by default up to 2 times. This happens about a minute after AWS takes the machine back, once cloudlease's presence check finds it gone, and the pool gets a replacement. Do nothing; the job shows `JOB_PREEMPTED` with `machine_lost`. It ends `JOB_FAILED` with `machine_released.not_rerun` only when it keeps getting interrupted (`retries_exhausted`) or nothing can run it in time (`out_of_reach`); tell Praveen then rather than resubmitting in a loop. Give an AWS pool a `--max` of at least 2, because an interrupted machine holds its place for a few minutes.
- **Without it:** the job ends `JOB_FAILED` with `machine_released` (`reason: interrupted`) and is not retried, so resubmit it.

GCP Compute Engine runs through explicit single-project classes in `MACHINES_CLASSES_GCP` (`gcp-n2-4c-spot`, `gcp-e2-4c-od`, `gcp-l4-spot`, `gcp-l4-flex`), pinned to Praveen's personal project `gen-lang-client-0828469940` (`ppraveen25@gmail.com`). It supports **Spot** (preemptible, multi-zone fallback), **On-Demand** (non-preemptible), and **Flex-start** (Dynamic Workload Scheduler, immediate or queued up to `flex_queue_secs`, `maxRunDuration` 10m–7d). Like AWS Spot, GCP Spot and Flex-start preemptions end the lease `interrupted` so `--job-retries` reruns the job; queued Flex-start classes add `flex_queue_secs` to their boot grace (18 min on `gcp-l4-flex`).

providers.md has the measurements, the interruption rates, the worked example, and what a real run needs.

## Run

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
- **Make every job safe to rerun.** An interrupted job runs again on its own (see AWS spot above), after its first run may have uploaded part of its output. So name each output after the job's input, upload it whole (write and then rename, or put the object in one call), and skip work whose output already exists. A job that saves checkpoints off the machine as it goes can resume from the last one. For jobs that cannot be rerun, create the pool with `--job-retries 0`. Any other lost machine (`heartbeat_lapsed`, `hard_deadline`) still ends its job `JOB_FAILED` with `machine_released`; fix the cause and resubmit.
- Wait with `homebased wait --next <job ids>` for runs under an hour. A longer run is long work: run it from a child thread that sleeps with `homebased wait --long <job ids>` (see [long waits](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/t3.md#sleeping-on-long-work)). One wait takes at most 16 ids, so for more jobs, start one wait for each group of 16.
- When every job has its final event, run `homebased --json pool release <pool>`. That saves the idle tail. Never release while jobs run: release deletes every machine at once.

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

## Where the details live

- [providers.md](references/providers.md): effective cost, provider facts, classes and caps, unconfirmed numbers, and the worked example
- homebased `docs/temporary-machines.md` and the `homebased` skill's [pools.md](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/pools.md): pool lifecycle, flags, error codes
- `~/code/research/dev-infra/cloudlease/README.md`: the cloudlease design, live test results, and the temporary machines contract
- `~/code/research/dev-infra/batch-compute-providers/README.md`: provider research, the speed model, and the afv-clean reference run
- `~/code/private-workbench/ops/cloudlease/machines-deploy.md`: deploying the Worker, classes, caps, and operator checks
- `~/code/cloudlease/apps/machines/wrangler.jsonc` and `https://cloudlease-machines.avencera.workers.dev/v1/health`: the source of truth for the Worker's live classes, caps, deployed version, and enabled providers (check both before quoting or creating a pool)
