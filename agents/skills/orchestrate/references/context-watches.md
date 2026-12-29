# Context watches

Compact limits: root `200k`, review thread `175k` (including Codex), Claude T3 subagents and child threads `250k`. Other Codex agents self-compact. Record limits and watch ids in the state file's Operations block:

```bash
# root: at start and after any restart or manual /compact, at its recorded limit
homebased --json thread watch --context-above <recorded-limit> --action compact
# Run only from the root when it opens or reuses the review thread.
homebased --json thread watch <review-thread-id> --context-above 175k --action compact
# each Claude T3 subagent, by the thread id delegate_task returned
homebased --json thread watch <thread-id> --context-above 250k --action compact
# stalls for T3 subagents; rerun after starting more
homebased --json thread watch --children --stalled-after 20m
```

`homebased t3 launch --child` arms both watches on a child thread itself (no context watch for a non-Claude child). Record the ids from its `watches.armed`, and run each command in `watches.failed` by hand.

- Never use `--children` for context watches (no model filter; stacks duplicate limits) or omit `--action compact` (notify-only wakes the root needlessly).
- Rewrite the state file at each phase boundary. After any compaction, re-read it first, use its Operations ids and commands, and add anything missing.
- Compact, cancel, message, or replace only threads in the root's tree, confirmed via `homebased --json thread context --children --live` or the Owners table.
