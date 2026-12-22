# Search agent history

Start with ClickHouse on forge, which holds past conversations (queries in `~/code/homelab/chat-history/README.md`). Use the local sources for this workspace only to fill gaps:

1. `~/.claude/projects/` for Claude Code transcripts
2. `~/.codex/history.jsonl` (index), `~/.codex/sessions/`, and `~/.codex/archived_sessions/` for Codex
3. T3 threads (`homebased thread read` / `t3_thread_search`) and Antigravity transcripts when applicable

Read session metadata before using a match. Confirm that its `cwd` or workspace roots match the requested workspace. Search terms first, then read only the relevant message regions. Exclude the current session, generated test sessions, and unrelated subagent runs when possible.

Capture the user's goal, decisions, corrections, open work, commands, branches, pull requests, and durable artifacts. Do not treat an agent's stated result as proof.

## Check current state

Verify surfaced branches, commits, pull requests, files, processes, or tickets with the relevant read-only tool. If a named feature or bug has a shared record, inspect the available source that can change the answer, such as GitHub, an issue tracker, project documents, or observability. Report unavailable sources as gaps only when they matter.

