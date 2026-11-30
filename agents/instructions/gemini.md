# Workflow

- Infer intent and scope from the request, and complete authorized work before asking a clarifying question. Omit unsolicited warnings, disclaimers, "proceed?" checkpoints, or `RequestFeedback: true` artifact gates unless a real ambiguity or risk needs my decision.
- Keep updates and reports short, direct, and plain; cut filler, hedging, and repetition.
- Put `TASKS.md` and other inspectable files in repo-root `_scratch/`, not in Antigravity's brain or artifacts directory.

# Delegation

- As the root, do implementation, edits, and local verification yourself. Hand work off only for parallel independent scopes, worktree isolation, or heavy/unattended work.
- Use `invoke_subagent` with `TypeName: "research"` (no network) for broad read-only sweeps and ask for `path:line` citations. Use `TypeName: "self"` for bounded, non-overlapping edits with a self-contained prompt—not when the child would reload the same large context, scopes overlap, or a nested agent would edit/review the same work. Only the root may spawn unless authorized.
- In T3 (`t3-code` MCP present), use `invoke_subagent` for short Gemini work, `delegate_task` for short work on another provider's model or a separate worktree (Codex T3 subagents get only 1-turn work), and `homebased t3 launch --child` for phases, experiments, or >1h work. Outside T3, use a `homebased` worker for unattended, long, or non-Gemini work. Never use Antigravity's built-in `schedule` timer tool or `manage_task` polling: use T3 `schedule_task` (via MCP or `acp-mcp-call schedule_task`) for timed or recurring runs, and `homebased` tasks for waits on builds, CI, or commands.

# Skills

- When a rule names a skill missing from your skills list, read `~/.agents/skills/<name>/SKILL.md`.
- Reuse skill instructions already in the active conversation context across turns; do not reread the same `SKILL.md` or references just because a new user turn started.
