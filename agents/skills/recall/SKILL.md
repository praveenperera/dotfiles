---
name: recall
description: Catch up or resume a topic across chats using past Claude, Codex, T3/Antigravity conversations, repo state, and linked records.
disable-model-invocation: true
---

# Recall

Build a current-state brief from history. A transcript records what happened. Live state determines what remains true.

1. Default to the active workspace and the last seven days, or the topic, workspace and range the user gives. Never search another workspace without a clear request.
2. Search [agent history](references/history.md), starting with ClickHouse on forge. Capture goals, decisions, corrections, open work and artifacts.
3. Verify surfaced branches, commits, pull requests, files, processes and tickets with a read-only tool, plus any shared record that can change the answer. An agent's stated result is not proof. Report unavailable sources only when they matter.
4. Return a short brief:
   - **Capsule:** the topic and current state, short enough to scan
   - **Threads:** one line per active or completed thread, with a verified status
   - **Problems:** the recurring failures, reversions or unknowns that affect what to do next
   - **Next move:** one concrete action

Cite sessions by timestamp or ID and shared records by their stable identifier. Keep private conversation details out of public artifacts.
