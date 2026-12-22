# Find the mistake classes

Inspect the evidence before proposing fixes:

- current conversation, artifacts, and recent commits, reverts, and review comments
- agent history for this workspace: ClickHouse on forge first (queries in `~/code/homelab/chat-history/README.md`), then, to fill gaps, Claude Code transcripts (`~/.claude/projects/`), Codex sessions (`~/.codex/sessions/`), and T3/Antigravity thread history (confirm the workspace matches before using a session)
- project `AGENTS.md`/`CLAUDE.md` and skill rules, especially rules the user had to restate after they were already written down
- comments explaining workarounds

Group mistakes into classes (a class counts once it happened twice, or once when an existing rule was violated). Repeated symptoms with one cause produce one fix; don't preserve a workaround when the underlying model or abstraction is wrong.
