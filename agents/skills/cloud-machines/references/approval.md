# Decide and get approval

## Requires

- homebased with `homebased pool` (from avencera/homebased#25). If `homebased pool list` is an unknown command, stop and say so.
- The pool coordinator: the daemon with `[pools]` and `[fleet.iroh]` config, `forge` today (replaced retired `code`). Run `pool` commands and submit pool jobs there; only it reaches pool machines.
- The installed `homebased` skill has `references/pools.md`, which ships with pools.
- A machine class in the deployed cloudlease machines Worker that fits the run, and Worker caps that allow it. **Always check `~/code/cloudlease/apps/machines/wrangler.jsonc` and `curl -s https://cloudlease-machines.avencera.workers.dev/v1/health` for live classes, caps, and enabled providers** before sizing or quoting a run (the `version` field names the deployed commit). See [Classes and caps](providers.md#classes-and-caps). Adding a class or raising a cap is an operator change by the runbook, with its own approval.

## When to use

1. GPU work prefers the homebased GPU queue on the Fleet (`forge`) first. Only use rented cloudlease GPU classes (`gcp-l4-spot`, `gcp-l4-flex`) when the Fleet is not enough and Praveen explicitly approves.
2. Builds and test suites go to the Fleet's CI classes (`homebased ci run --class rust|android|xcode|sim`), not to a pool.
3. CPU batch work runs on the Fleet when it can finish there by its deadline: `forge` costs nothing. Estimate its wall time on `forge` from one timed unit and the memory it can have (the `fleet` skill). For the afv-clean reference run, retired `code` needed about 22 hours while GPU jobs shared it and about 11 hours without them.
4. Use a pool only when the Fleet cannot finish in time, or Praveen asks for one. Say which in the approval request.

## Ask Praveen first

Creating a pool creates billable machines. Before `pool create`, get Praveen's approval for: the class, `--max`, `--deadline`, `--spend-cap`, your effective-cost estimate, the worst case, and the expected wall time. On an hourly provider the worst case is the spend cap plus one hour per machine, because the hour that crosses the cap bills when it starts. Skip the request only when he already approved this run with these limits or looser ones; a higher limit is a new request.

- In a root thread, ask in the turn's final message and end the turn.
- In a child thread, send the request to the parent with `homebased message send --machine <machine> --thread <parent thread> --message "<request>"`, or report `blocked`; the root asks Praveen.
- In a worker, report `blocked` with the request in the notes. `waiting` needs a task or job to wait on, and nothing exists yet.
- When the run is time-bound and Praveen may be away, also send one line with `homebased notify test --message "<request>"`. It is homebased's only ntfy send command today and adds the machine name.

Do not create anything while you wait. A Worker change (new class, higher caps, redeploy) also needs approval, and follows `~/code/private-workbench/ops/cloudlease/machines-deploy.md`.
