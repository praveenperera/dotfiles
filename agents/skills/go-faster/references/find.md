# Find the rules

1. Instruction files the run changed: in each repository the run writes to, `git log --since=<run start> --format='%h %ad %s' -- '*CLAUDE.md' '*AGENTS.md' '*GEMINI.md'`, then read the current files.
2. The run's state files: `_scratch/<task>/TASKS.md`, its area files, and any rules section in them.
3. Prompts of scheduled tasks bound to the run's project (`list_scheduled_tasks`), and standing briefs that child threads reread.

List every rule with its file and the commit that added it.
