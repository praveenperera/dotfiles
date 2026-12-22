# State file

Keep `TASKS.md` under ~150 lines and rewrite sections in place (never append). Move done items and history to `JOURNAL.md` in the same directory (append-only, never read back), and long detail to linked per-agent files. When trimming `TASKS.md`, **never drop rules from `## Rules (do not trim)`** (combine or tighten overlapping rules without losing any constraint).

## Run directory

Put each run in its own `_scratch/<short-task>/` (pick another name if taken): `TASKS.md`, `JOURNAL.md`, PR bar file, and root-side per-agent files. Record the directory's absolute path at the top of `TASKS.md` and in every brief. Delete any files placed outside `_scratch/` when the run ends (copy durable findings and decisions to `~/code/research` first).

## Rules

- Write each goal in the user's words; put standing user directives and run rules in `## Rules (do not trim)` once so briefs link to it.
- Keep every standing rule in `## Rules (do not trim)` when pruning completed tasks from `TASKS.md`: you may combine or tighten overlapping rules as they accumulate, but never drop a rule or lose a constraint unless the user explicitly rescinds it (log any rescission or change in `JOURNAL.md`).
- One line per settled decision; when overriding an earlier decision, delete the old line and log the change in `JOURNAL.md`.
- Record every id when created: T3 subagent task and thread ids, child thread ids with machine and parent, homebased task/job/wait/watch ids (with limits), scheduled task ids, and PR numbers.
- Record commands in the exact form that worked.
- Preserve recovery instructions, availability, deferred decisions and any [one-hour check](results.md) on every rewrite. Add missing recovery instructions to older runs. A missing availability line means available.

## Template

```markdown
# <task>: root state

After compaction, read this file first. Resume the current run using ~/.agents/skills/orchestrate/SKILL.md.
If already away or the user says “enable away mode”, “I’m away” or “I’m back”, follow ~/.agents/skills/orchestrate/references/away.md before acting.

Run directory: <abs path, e.g. /home/me/code/app/_scratch/auth-migration>
Availability: available
Deferred decisions: none

## Goals
<!-- One row per user goal in their words; update Standing on every status -->
| Goal (user's words, time set) | Done looks like | Standing | Next decisive check |
|---|---|---|---|
| <goal> | <measurable done condition> | on track / at risk / off track: <plain-language reason> | <deciding check and when> |

- Deadline: <if any>
- Out of scope: <...>

## Owners
| Item | Owner (T3 subagent task id, or child thread id and machine) | Model and effort | State |
|---|---|---|---|

## Rules (do not trim)
<!-- Non-trimmable: when trimming completed work from TASKS.md, you may combine or tighten overlapping rules as they add up, but never drop a rule or lose its constraint unless the user explicitly rescinds it (log the change in JOURNAL.md). Briefs link here. -->

## Corrections already made
<!-- One line each: wrong, right, affected agent(s) -->

## Settled decisions
<!-- One line each: time, decision, reason. Replace overrides in place -->

## Operations
- Started: <original start date and time>
<!-- Long runs only: model log path, one-hour check pending until <time> or done with decision and reason. Preserve on resume -->
- Live T3 subagents: <task id, thread id, scope>
- Child threads: <thread id, machine, link, parent, scope, reported?>
- Waits and jobs: <homebased task/job ids, wait id or sleep, outcome meaning>
- Watches and schedules: <scheduled task ids, watch ids and limits from `homebased thread watches`>
- Commands: <exact forms that worked>

## Progress
- Formula: <% done formula, e.g. items met / planned>
- Latest (<time>): <last status bottom line and goal lines>

## Next
- [ ] <open item, owner, next step>
```
