---
name: orchestrate
description: "Coordinate 3+ subagents, child threads, PRs, PR stacks, or queued jobs across a long run with a compaction-safe state file. Not for single-turn subagents or fanout hand-offs."
---

# Orchestrate

Every root tool call re-reads the root's whole context, so the root keeps its context small, spends tokens in the agents it starts, and keeps enough state on disk to recover after compaction. [use-agents](../use-agents/SKILL.md) picks each agent's model, effort and runner; this skill covers what the root does around them.

| Read | When |
|---|---|
| [state-file.md](references/state-file.md) | before the first agent starts |
| [briefs.md](references/briefs.md) | before writing each brief |
| [ops.md](references/ops.md) | on a blocked report or stall, before replacing an agent, changing a context limit, or compacting the root yourself |
| [stacks.md](references/stacks.md) | when the run coordinates stacked PRs |

## Start

1. Once the thread becomes the orchestrator, rename it `ROOT: <short description>` with `t3_thread_update` (`action: "rename"`, no `threadId`). A child thread that orchestrates its own agents keeps a plain title.
2. Agree the scope before any fan-out: the goals, the done condition for each, what is out of scope, and who owns what. Ask questions in one batch. Start no research sweeps or implementers until the scope is settled.
3. Create the run directory and state file from [state-file.md](references/state-file.md) before the first agent starts. Write each goal in the Goals table in the user's words, since every status reports against that table. Put the standing rules in its Rules section once; briefs link to it.
4. Verify the premise before spawning. When a brief starts from an old doc, note or issue, run one quick read-only lookup (an `Explore` subagent or a grep) to confirm the files and architecture it names still match.
5. Set the watches in "Context watches".

## Coordinate, don't implement

- The root reads its agents' final reports, the state file, and the command output it needs for a decision. It reads an agent's full diff only for an irreversible decision such as final acceptance, and always checks the diff of its own integration fixes.
- Agents do the edits, builds, test loops, CI fixes, log reading and reviews. Send wide reading to `Explore` subagents. Keep in-session Agent subagents to lookups that finish this turn under about 150K context (100K on Haiku).
- The root edits its state file and makes integration fixes of a few lines. A second edit-build-test cycle on the same problem goes to a child thread.
- On an agent's wakeup, read the report, update the state file, and hand fixes and PR updates to a child thread, so the root stays free to talk with the user.

## Agents

- Follow the runner split in your instructions: implementation passes, PRs, investigations with a deliverable, and reviews that may branch or spawn are child threads (`homebased t3 launch --child`, never `t3_thread_launch`); T3 subagents take only quick read-only leaf work, such as the Sol review an implementer starts.
- Write each brief from [briefs.md](references/briefs.md). A PR-producing brief missing its required lines does not go out.
- The implementer owns its review loop: it runs [sol-review](../sol-review/SKILL.md) and reports the final verdict. The root does not relay findings between reviewer and implementer.
- Give each child thread one coherent phase, and hand the next phase to a fresh child thread with the state file and the previous report. A follow-up of a few turns on the same change can stay with the same agent.
- Never mention context sizes, limits or compaction in a brief or message, and never tell an agent to stop or hand off because of context. An agent that knows its limit stops early, and every handoff re-reads the same setup. Context size or compaction count is never a reason to replace an agent.
- Never wait on, poll or relay an agent's tasks or jobs. Do not call `task_status` on a running T3 subagent or read an agent's thread in a loop; completions and child-thread reports wake the root.
- Track agents with `homebased --json thread context --children` (`--live` adds state, model and context size), not from memory.
- Settle each child thread as soon as you accept its final report and owe it no follow-up. If its `settled` flag is still `false`, run `t3_thread_organize` (with `environmentId` for another machine); unsettled children clutter the list and keep their watches alive.
- A notification that says nothing changed is a defect in the brief. Tell that agent once how to keep its wait alive, and fix the template.

## Shared resources have one owner

- The root owns disk cleanup, queue order and priority, shared locks, handoffs between agents, and rebases or merges across PRs. Agents put requests in their reports and do not act on them.
- Run independent work now. Hold work back only for a reason written in the state file.
- Run the cheapest upstream check first and chain downstream work on its result (homebased `--after`). Do not hold a scarce resource, such as a GPU lease or device lock, during work that does not need it: build in a CPU `homebased task run` and submit the GPU job with `--after <build-task-id>`.

## Decide and log

- Decide reversible calls yourself, and add one line with the time and the reason to the state file's settled decisions. Ask the user only about irreversible or outward-facing calls, or calls the user has kept for themselves, and batch those questions.
- When the user corrects something, record it in the state file and send it only to the agents it applies to, naming each one.

## Status

Use this format every time, in this order:

1. **Bottom line:** one or two sentences on whether we are getting what we set out to do. When the honest answer is "unlikely" or "no", say that first.
2. **Goals:** one line per Goals row: on track, at risk or off track; what changed since the last status; the next check that decides it.
3. **Needs you:** each decision with its options and a recommendation, or "nothing".
4. **Details:** Done (a percentage from the state file's progress formula); Left (each open item with owner and next step); Time left (finish estimate and slack against any deadline); Issues (blockers, failures, stalls); workstream notes, each naming the goal it moves.

Parts 1 to 3 must stand alone in about ten lines for someone who has not followed the run: no job ids, thread ids, SHAs, internal code names or parameter values unless the user uses them. No closing "what this means" section. A "quick update" or "TLDR" gets parts 1 to 3 and one line offering the details.

Every update, milestone ping and report page meets the same bar: open with what changed for us in plain English (what we now keep, cut, speed up or stop spending on, and how it moves our odds or timeline), then the numbers. A report page shows the current verdict, overwritten as results land, never a running log; per-item drill-downs stay out or in a collapsed `<details>` unless asked for.

Send a status at phase boundaries, on any schedule the user sets, and when asked, not for every event. Each time, update Standing in the Goals table and replace the Latest block in the state file.

## Context watches

| Thread | Compact watch |
|---|---|
| Root | 200K |
| Claude T3 subagents and child threads | 250K |
| Codex agents | none; they compact themselves |
| Agent-tool subagents | none; scope them small (see above) |

Set these, and record each limit and returned watch id in the state file's operations block:

```bash
# root: at the start, and again after every restart or manual /compact, at its recorded limit
homebased --json thread watch --context-above <recorded-limit> --action compact
# each Claude T3 subagent or child thread when you start it, by the thread id delegate_task or `t3 launch --child` returned
homebased --json thread watch <thread-id> --context-above 250k --action compact
# stalls for all live direct agents; rerun after starting more
homebased --json thread watch --children --stalled-after 20m
```

- Never use `--children` for context watches: it has no model filter and stacks duplicate limits. Never add a notify-only context watch (no `--action`); it wakes the root for a turn that runs the same compaction by hand.
- Rewrite the state file at every phase boundary, so a compaction loses nothing. After any compaction, re-read the state file first and take ids and commands from its operations block; add anything that was missing.
- Compact, cancel, message or replace only threads in the root's own tree, confirmed with `homebased --json thread context --children --live` or the Owners table. A compaction cannot be undone.
