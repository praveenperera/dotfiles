---
name: go-faster
description: "Prune the standing rules that agents wrote for themselves during a long run, in instruction files, run state files and scheduled prompts. Keep only rules the user asked for, rules backed by a real incident, and pointers to code that enforces a rule; delete the rest. Use when the user invokes $go-faster or /go-faster, when a scheduled prune pass names this skill, or when a long orchestrator run has piled up rules. Never adds rules."
---

# Go faster

Long runs with many subagents pile up rules the agents made up for themselves. A few prevent real mistakes. Most slow down every later agent, which has to read and obey them, and copies drift until they contradict each other. This pass removes them.

## Find the rules

1. Instruction files the run changed: in each repository the run writes to, `git log --since=<run start> --format='%h %ad %s' -- '*CLAUDE.md' '*AGENTS.md' '*GEMINI.md'`, then read the current files.
2. The run's state files: `_scratch/<task>/TASKS.md`, its area files, and any rules section in them.
3. Prompts of scheduled tasks bound to the run's project (`list_scheduled_tasks`), and standing briefs that child threads reread.

List every rule with its file and the commit that added it.

## Sort each rule

1. **The user asked for it.** A user message, or the user's own edit, asks for it. Keep it and word it once. If you can't find the request, it doesn't count, unless it guards secrets, account safety, or data loss. Then keep it and list it under "needs the user".
2. **Code enforces it.** A guard, test, type, lint, or hard failure already blocks the mistake. Replace the prose with a one-line pointer to that code.
3. **An incident backs it.** A note or commit records a real bug or loss that the rule would have stopped. Keep one copy, scoped to the case that went wrong rather than to every edit.
4. **Everything else:** speculative, process-only, session-scoped, or a copy. Delete it.

Also fix these:

- **Copies.** Keep one canonical copy, in the repository that owns the code or ops. Elsewhere, leave a one-line pointer only where readers would not otherwise load the canonical file.
- **Rules that contradict each other, or read as if they do.** Reword them into one.
- **Scheduled audits.** Remove an audit whose premise the user never set, such as hunting for sabotage. Also remove one that restates rules enforced elsewhere. Keep any real work the audit does, such as queue triage.
- **Gates that fire on every edit** when the incident behind them needed one check per change set.

## Apply

- Edit in place and preserve unrelated changes. Commit with each repository's own rules (`cmd git commit-paths` where its `CLAUDE.md` says so).
- Send one short message to the orchestrator thread that owns the run. Name the rules you removed and where the kept ones live, so it doesn't add them back.
- Report a table of each rule: where it lived, the verdict (kept, pointer, merged, deleted) and the reason. Put "needs the user" items first.

## Don't add rules

This pass only removes or merges rules. If a mistake keeps happening, propose a test, guard, or type that blocks it, and leave the prose out.
