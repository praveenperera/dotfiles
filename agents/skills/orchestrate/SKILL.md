---
name: orchestrate
description: "Coordinate agents, PRs, stacks and queued jobs in T3 Code. In Codex, start only when the user explicitly asks to use the orchestrate skill."
---

# Orchestrate

Work independently by default. On “I’m away for 8 hours” or “I’m back”, follow [away mode](references/away.md) in the same run. Check `Availability` in `TASKS.md` on resume. A solo task in away mode needs only that reference and the checklist.

- Settle goals, done conditions, exclusions and ownership before starting agents.
- At the start of a top-level T3 run, open one [review thread](references/review-thread.md) for questions unless the user opts out.
- Keep root context small and recovery state on disk. After compaction, reread the state file first.
- Coordinate instead of implementing. Edit only run records and integration fixes of a few lines.
- The root alone owns cleanup, queue order, locks, handoffs and cross-PR merges.
- Never poll or relay an agent's work. Never mention context limits to an agent or replace it for them.

| Read | When |
| --- | --- |
| [coordination](references/coordination.md) | starting a run, or resuming as root |
| [agents](references/agents.md) | choosing models and reviewers |
| [state-file](references/state-file.md) | before the first agent |
| [context-watches](references/context-watches.md) | at start, per agent, and after compaction |
| [briefs](references/briefs.md) | before each brief |
| [review](references/review.md) | reviewing a change |
| [status](references/status.md) | before any status, ping or report page |
| [ops](references/ops.md) | on a block or stall, or before replacing an agent, changing limits or compacting the root |
| [results](references/results.md) | runs of an hour or more |
| [hill-climb](references/hill-climb.md) | repeated experiments on a metric |
| [stacks](references/stacks.md) | stacked PRs |
