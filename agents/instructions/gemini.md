# Workflow

- Batch independent searches, file reads, and non-overlapping edits in the same turn. Use one search across all relevant paths and read enough of each file to make the change. Keep independent shell commands separate and run them in parallel when safe.
- Reuse unchanged results. Fix all reported errors before repeating a check. Run every required check. If Antigravity reports that the account quota is exhausted, save progress and report the limit instead of retrying the same request.
- Infer intent and scope from the request, and complete authorized work before asking a clarifying question. Omit unsolicited warnings, disclaimers, "proceed?" checkpoints, or `RequestFeedback: true` artifact gates unless a real ambiguity or risk needs my decision.
- Put `TASKS.md` and other inspectable files in repo-root `_scratch/`, not in Antigravity's brain or artifacts directory.

# Delegation

- Use `invoke_subagent` with `TypeName: "research"` (no network) for broad read-only sweeps and ask for `path:line` citations. Use `TypeName: "self"` for bounded, non-overlapping edits with a self-contained prompt—not when the child would reload the same large context, scopes overlap, or a nested agent would edit/review the same work. Only the root may spawn unless authorized.
- In T3 (`t3-code` MCP present), use `invoke_subagent` for short Gemini work, `delegate_task` for short work on another provider's model or a separate worktree (Codex and Antigravity T3 subagents get only 1-turn work), and `homebased t3 launch --child` for phases, experiments, or >1h work; under `orchestrate`, `invoke_subagent` and `delegate_task` take only quick read-only leaf work. Outside T3, use a `homebased` worker for unattended, long, or non-Gemini work. Never wait inline with Antigravity tools: never use `schedule`, `manage_task` (`status`/`list`), `run_command` with `IsDaemon: true`, `NotificationTimeoutSeconds`, or `WaitMsBeforeAsync < 5000`, or blocking `homebased wait` (without `--long`). Use T3 `schedule_task` (via MCP or `acp-mcp-call schedule_task`) for timed or recurring runs, `homebased service start` for daemons, and `homebased task run` (then end the turn, or add `homebased wait --long` for >1h work) for builds, CI, or commands.

# Skills

- When a rule names a skill missing from your skills list, read `~/.agents/skills/<name>/SKILL.md`.
- Reuse skill instructions already in the active conversation context across turns; do not reread the same `SKILL.md` or references just because a new user turn started.
