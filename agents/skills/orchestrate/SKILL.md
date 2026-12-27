---
name: orchestrate
description: "Coordinate T3 work. Codex requires an explicit request to use the orchestrate skill. Other clients also use it for 3+ agents, PRs or jobs and away mode."
---

# Orchestrate

Work independently. On resume, read [TASKS.md](references/state-file.md) first and check availability. For “I’m away” or “I’m back”, follow [away mode](references/away.md). Solo away tasks need only that guide and the checklist.

- [Start or resume](references/coordination.md). Set scope, ownership and completion criteria before launch.
- In T3, start one [review thread](references/review-thread.md) for questions unless the user opts out.
- Edit only run records and small integration fixes. The root alone owns cleanup, queue order, locks, handoffs and cross-PR merges.
- Never poll agents, relay their work, discuss their context limits or replace them for context.

Read [model selection](references/agents.md) and [briefs](references/briefs.md) before assignments. Set [watches](references/context-watches.md) at startup, per agent and after compaction.

Read the relevant guide before [code review](references/review.md), [status updates or reports](references/status.md), [stacked PRs](references/stacks.md), [runs of an hour or more](references/results.md) or [repeated experiments](references/hill-climb.md). Use [operations](references/ops.md) for blocks, stalls, replacements, limit changes or root compaction.
