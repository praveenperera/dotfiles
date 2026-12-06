# Operations

Read this on a blocked report or stall, before replacing an agent, changing a context limit, or compacting the root yourself. Command details are in [homebased threads.md](../../homebased/references/threads.md).

## Blocked or stalled agents

- On `blocked`, act on the reason. Answer a decision with `t3_thread_send`, or `homebased message send` for a child thread on another machine. Resolve a credential, resource or dependency block, then tell the agent to continue. Do not replace it.
- An agent has stalled when it has no final report and no live work. The stall watch sends `THREAD_STALLED` once a thread sits idle with nothing due to wake it; do not write a polling script. On that event, or when you suspect a stall, check once with `homebased --json thread context --children --live`, or `t3_thread_read` with a small `limit` and `runLimit` 1. An agent waiting on a credential, resource or dependency, or a child thread sleeping on long work, has not stalled. Do not nurse an agent with repeated messages.
- A top-level thread launched without `--child` needs its own `homebased --json thread watch <ref> --stalled-after 20m`, and `homebased thread unwatch <watch-id>` when its final report arrives, since afterwards it looks the same as a stall.

## Steering and compacting an agent

- To compact an agent, run `homebased --json thread compact <ref>`. It compacts an idle or waiting agent at once; one running a turn answers `queued` and compacts when the turn ends.
- To steer it, tell it what to do, such as "finish the current item, update your progress file, and report". Neither one mentions its context.
- Do not compact a thread again soon after it compacted; that loses detail and saves little.

## Replacing an agent

- Replace an agent only when it is confirmed dead, or when it repeats the same disproved action or breaks the same stated invariant after one correction with no new evidence. Record both occurrences and the correction in the state file first. A failed test or a valid wait is not a reason.
- Stop the old one first: `task_cancel` for a T3 subagent's run, or interrupt a child thread and settle it with `t3_thread_organize`. Then start a fresh agent from the state file, its last report and its progress file.

## Context limits

- Adjust within: root 150–250K; Claude agents 200–300K, up to the model's ceiling only to let an agent finish an item that is nearly done. Codex agents compact themselves at about 210–270K.
- Each Claude model's ceiling is its auto-compact window in `~/.claude/settings.json`: 375K for Opus 5.5, 256K for Sonnet 5.5 and Haiku 5.5. Claude Code compacts mid-turn at that size, so a watch at or above it never fires.
- Why these numbers (`~/code/research/agents/context-size-vs-token-cost-2026-11.md`): each extra 100K adds about $0.02 to every Opus call, a compaction costs about $0.50 and pays for itself in 10 to 15 calls, and a fresh agent costs about $1.27 before its first edit. Compacting at 250K beats handing off at 150K or running to 400K, with little loss of quality.
- Reviews and other subagents a child thread starts get no watch, since the root does not learn their thread ids and they are usually Codex.
- To change one thread's limit, run `homebased thread unwatch <watch-id>` on its current context watch, then `homebased --json thread watch <ref> --context-above <limit> --action compact`. A watch with another limit is a second watch, and the lower limit still fires first. Record the change and reason in settled decisions and the new id in the operations block.
- Rerunning a watch at the same limit reuses a live one and re-arms one that ended, for example with `caller_gone`.
- Context watches compact without waking the root; the root hears about it only when a compaction cannot start.

## Compacting the root

- A root compaction wakes the root only when no T3 subagent, child thread, task or job is still due to report; otherwise the next report resumes it.
- While something is still due to report, run `homebased --json thread compact` with no reference. Mid-turn it answers `queued`, T3 compacts the root once the turn ends, and nothing else wakes it.
- Otherwise run `homebased --json thread watch --context-above <limit> --action compact --once` with a limit a few thousand tokens below the root's current size and different from its persistent watch's limit (the same limit would turn that watch into a one-shot), then end the turn. The watch compacts the root and wakes it.
