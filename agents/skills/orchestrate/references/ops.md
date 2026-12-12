# Operations

Command details are in [homebased threads.md](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/threads.md).

## Blocked or stalled agents

- On `blocked`, resolve the cause instead of replacing: answer decisions via `t3_thread_send` (or `homebased message send` on another machine), or unblock credentials, resources, or dependencies and tell the agent to continue.
- A stall means no final report and no live work (waiting on a block or sleeping on long work is not a stall). On `THREAD_STALLED` or suspected stall, check once with `homebased --json thread context --children --live` or `t3_thread_read` (small `limit`, `runLimit: 1`). Never poll or send repeated check-ins.
- Non-child top-level threads need their own `homebased --json thread watch <ref> --stalled-after 20m`, and `homebased thread unwatch <watch-id>` once they report.

## Steering and compacting an agent

- Compact via `homebased --json thread compact <ref>` (runs now if idle or waiting; returns `queued` and compacts after the turn if active). Do not re-compact soon after a compaction.
- Steer with concrete next actions (e.g., "finish the current item, update your progress file, and report"), never mentioning context.

## Replacing an agent

- Replace only when confirmed dead, or when it repeats the same disproved action or breaks the same stated invariant after one correction with no new evidence (log both occurrences and the correction in the state file first). A failed test or valid wait is not grounds.
- Stop the old agent first (`task_cancel` for a T3 subagent; `homebased thread interrupt --stop <ref>` and `t3_thread_organize` for a child thread), then launch a fresh one from the state file, its last report, and its progress file.

## Context limits

- Adjust within: root 150-250K; Claude agents 200-300K (up to model ceiling only to finish a nearly done item).
- Keep watches below the model's Claude Code auto-compact ceiling in `~/.claude/settings.json` (375K for Opus 5.5).
- To change a limit, run `homebased thread unwatch <watch-id>` first, then `homebased --json thread watch <ref> --context-above <limit> --action compact` (a new limit adds a second watch, and the lower limit still fires first). Log the change and reason in settled decisions and the new id in Operations.
- Rerunning a watch at the same limit reuses a live watch or re-arms an ended one (e.g., `caller_gone`).

## Compacting the root

- If a T3 subagent, child thread, task, or job is still due to report: run `homebased --json thread compact` (no ref) and end the turn. It compacts after the turn without waking the root; the next report resumes it.
- If nothing is due to report: run `homebased --json thread watch --context-above <limit> --action compact --once` with `<limit>` a few thousand tokens below current size and different from the persistent watch's limit (same limit turns the persistent watch into a one-shot), then end the turn. The watch compacts and wakes the root.
