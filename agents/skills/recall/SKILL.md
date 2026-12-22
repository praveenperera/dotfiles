---
name: recall
description: Catch up or resume a topic across chats using past Claude, Codex, T3/Antigravity conversations, repo state, and linked records.
disable-model-invocation: true
---

# Recall

Build a current-state brief from history. A transcript records what happened. Live state determines what remains true.

## Set the boundary

Default to the active workspace and the last seven days. Use the topic, workspace, and time range that the user gives. Never search another workspace without a clear request.

## Search agent history

Start with ClickHouse on forge, which holds past conversations (queries in `~/code/homelab/chat-history/README.md`). Use the local sources for this workspace only to fill gaps:

1. `~/.claude/projects/` for Claude Code transcripts
2. `~/.codex/history.jsonl` (index), `~/.codex/sessions/`, and `~/.codex/archived_sessions/` for Codex
3. T3 threads (`homebased thread read` / `t3_thread_search`) and Antigravity transcripts when applicable

Read session metadata before using a match. Confirm that its `cwd` or workspace roots match the requested workspace. Search terms first, then read only the relevant message regions. Exclude the current session, generated test sessions, and unrelated subagent runs when possible.

Capture the user's goal, decisions, corrections, open work, commands, branches, pull requests, and durable artifacts. Do not treat an agent's stated result as proof.

## Check current state

Verify surfaced branches, commits, pull requests, files, processes, or tickets with the relevant read-only tool. If a named feature or bug has a shared record, inspect the available source that can change the answer, such as GitHub, an issue tracker, project documents, or observability. Report unavailable sources as gaps only when they matter.

## Return a short brief

- **Capsule:** at most five bullets that state the topic and current state
- **Threads:** one line per active or completed thread, with a verified status
- **Problems:** at most five recurring failures, reversions, or unknowns
- **Next move:** one concrete action

Cite local sessions by timestamp or session ID and shared records by their stable identifier. Keep private conversation details out of public artifacts.
