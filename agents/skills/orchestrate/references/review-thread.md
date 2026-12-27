# Review thread

Use one quiet T3 thread for questions and decisions. Treat “fix this” or “start the work” as instructions to tell the root to assign the work to child threads. The review thread never executes the work or starts child threads. It may start read-only research subagents only when the user explicitly asks it to do so. Keep [independent code reviews](review.md) separate.

## Connect the threads

Only the top-level T3 root starts a review thread. Reuse an existing one. Record the link or the user's opt-out (“no review thread”) in `TASKS.md` so it survives a restart.

The usual pair is **Gemini 4 Neon at high** for the root and **GPT-6.3 Astra at low** for questions. Keep the current root and honor model choices. Select the Codex instance from `homebased --json t3 projects`. Use `--reply-route` so the thread can contact the root without keeping it waiting for a child report.

```sh
homebased --json t3 launch --project "<project>" --title "REVIEW: <topic>" \
  --provider "<codex-instance>" --model gpt-6.3-astra --model-option reasoningEffort=low --reply-route \
  --message "Answer questions about <goal> briefly. Check <absolute TASKS.md path> and read relevant messages from T3 root $T3CODE_THREAD_ID with t3_thread_read. Ask the root about gaps and pass user decisions back. Forward requests to make changes or start work to the root for assignment to child threads. Never do the work yourself or start child threads. Start read-only research subagents only if the user explicitly asks you to use subagents for research."
```

Give the user the returned `thread.link`. If the user supplies a thread, send it the same brief with the root link. The root answers requests via `t3_thread_send` and records decisions in `TASKS.md`. Keep routine updates in the root.
