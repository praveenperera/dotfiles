---
name: orchestrate
description: "Coordinate 3+ agents, PRs, stacks or queued jobs in T3 Code. Also use for explicit away mode requests such as I’m away for 8 hours, and for I’m back during an active run."
---

# Orchestrate

Work independently by default. When the user says “I’m away for 8 hours” or “I’m back”, follow [away mode](references/away.md) in the same run. Check `Availability` in `TASKS.md` on resume. For a solo task in away mode, use only that reference and the checklist.

Keep root context small and recovery state on disk. Choose [models and reviewers](references/agents.md) before writing briefs.

| Read | When |
|---|---|
| [state-file.md](references/state-file.md) | before starting the first agent |
| [briefs.md](references/briefs.md) | before writing each brief |
| [results.md](references/results.md) | only for runs expected to last an hour or more, or when a run reaches one hour |
| [status.md](references/status.md) | before any status update, milestone ping, or report page |
| [ops.md](references/ops.md) | on a block or stall, before replacing an agent, changing a context limit, or compacting the root |
| [hill-climb.md](references/hill-climb.md) | when running repeated experiments to improve a measured result |
| [stacks.md](references/stacks.md) | when coordinating stacked PRs |

## Start

1. For a new run, rename the root thread to `ROOT: <short description>` via `t3_thread_update` (`action: "rename"`, omit `threadId`). Child threads that orchestrate keep a plain title.
2. Settle scope before spawning any sweeps or implementers: goals, done conditions, out-of-scope items, and ownership. Defer unresolved questions in away mode.
3. Create the run directory and state file per [state-file.md](references/state-file.md) before starting agents.
4. If a brief relies on an old doc, note, or issue, verify its files and architecture with one quick read-only lookup (`Explore` or grep) before spawning.
5. Set the watches in [Context watches](#context-watches).

## Coordinate, don't implement

- Read only agent final reports, the state file, and decision-relevant command output. Read an agent's full diff only for irreversible decisions (such as final acceptance); always check diffs of your own integration fixes.
- Assign edits, builds, tests and reviews using the [launch rules](references/agents.md#launch).
- Edit only the run records and small integration fixes (a few lines); hand any second edit-build-test cycle on the same problem to a child thread.
- On wakeup, read the report, update the state file and assign follow-up work to a child thread. For long runs, keep logging cheap. Copy facts from reports and make one quick model check after an hour. Only analyze performance in depth on request.

## Agents

- Write briefs from [briefs.md](references/briefs.md); never send a PR-producing brief missing its required lines.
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
- While the user is available, send status at phase boundaries, on user schedule, or when asked (not per event). Format every status, milestone ping, and report page per [status.md](references/status.md).

## Context watches

Compact limits: root `200k`, Claude T3 subagents and child threads `250k`, Codex self-compacts. Record limits and watch ids in the state file's Operations block:

```bash
# root: at start and after any restart or manual /compact, at its recorded limit
homebased --json thread watch --context-above <recorded-limit> --action compact
# each Claude T3 subagent, by the thread id delegate_task returned
homebased --json thread watch <thread-id> --context-above 250k --action compact
# stalls for T3 subagents; rerun after starting more
homebased --json thread watch --children --stalled-after 20m
```

`homebased t3 launch --child` arms both watches on a child thread itself (no context watch for a non-Claude child). Record the ids from its `watches.armed`, and run each command in `watches.failed` by hand.

- Never use `--children` for context watches (no model filter; stacks duplicate limits) or omit `--action compact` (notify-only wakes the root needlessly).
- Rewrite the state file at each phase boundary. After any compaction, re-read it first, use its Operations ids and commands, and add anything missing.
- Compact, cancel, message, or replace only threads in the root's tree, confirmed via `homebased --json thread context --children --live` or the Owners table.
