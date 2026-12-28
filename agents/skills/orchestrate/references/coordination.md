# Coordinate a run

## Start

1. For a new run, rename the root thread to `ROOT: <short description>` via `t3_thread_update` (`action: "rename"`, omit `threadId`). Child threads that orchestrate keep a plain title.
2. Settle scope before spawning any sweeps or implementers: goals, done conditions, out-of-scope items, and ownership. Defer unresolved questions in away mode.
3. Create the run directory and state file per [state-file.md](state-file.md) before starting agents.
4. If a brief relies on an old doc, note, or issue, verify its files and architecture with one quick read-only lookup (`Explore` or grep) before spawning.
5. Set the watches in [Context watches](context-watches.md).

When parallel implementations share a domain, consider agreeing early on shared types and interfaces, who owns each shared implementation, and one concrete integration test that defines success. Match the effort to the overlap. Independent experiments and research can start immediately.

## Coordinate, don't implement

- Read only agent final reports, the state file, and decision-relevant command output. Read an agent's full diff only for irreversible decisions (such as final acceptance); always check diffs of your own integration fixes.
- Assign edits, builds, tests and reviews using the [launch rules](agents.md#launch).
- Edit only the run records and small integration fixes (a few lines); hand any second edit-build-test cycle on the same problem to a child thread.
- On wakeup, read the report, update the state file and assign follow-up work to a child thread. For long runs, keep logging cheap. Copy facts from reports and make one quick model check after an hour. Only analyze performance in depth on request.

## Agents

- Write briefs from [briefs.md](briefs.md); never send a PR-producing brief missing its required lines.
- Implementers own the review loop in their brief and report the final verdict. Keep the review independent. Never relay findings between reviewer and implementer.
- Give each child thread one coherent phase (do not split a phase for context); start the next phase in a fresh child thread with the state file and prior report. Short follow-ups on the same change can reuse the agent.
- Never mention context size, limits, or compaction to an agent, never tell it to stop or hand off for context, and never replace it for context size or compaction count.
- Never wait on, poll, or relay an agent's tasks or jobs, or read its thread in a loop; completions and reports wake the root.
- Track agents with `homebased --json thread context --children` (`--live` for active only), not from memory.
- Settle each child thread once you accept its report and owe no follow-up: if its `settled` flag is `false`, run `t3_thread_organize` (with `environmentId` for another machine).
- If an agent notifies with no progress, tell it once how to keep its wait alive and fix the brief template.

## Shared resources

- The root exclusively owns disk cleanup, queue order and priority, shared locks, agent handoffs, and cross-PR rebases or merges; agents only request them in reports.
- Launch independent work immediately; hold work back only for a reason recorded in the state file.
- Run the cheapest upstream check first and chain downstream work via homebased `--after`. Do not hold scarce resources (GPU leases, device locks) during CPU steps: build in `homebased task run` and submit the GPU job with `--after <build-task-id>`.

## Decide and log

- Make reversible calls yourself and log one line (time, decision, reason) in settled decisions. Ask only for decisions that need the user. While away, record them for later and continue independent work.
- Log user corrections in the state file and send each only to the affected agents, naming them.
- While the user is available, send status at phase boundaries, on user schedule, or when asked (not per event). Format every status, milestone ping, and report page per [status.md](status.md).
