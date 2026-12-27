# Review thread

Use one quiet T3 thread for questions and decisions. The root runs the work and receives agent reports. Keep [independent code reviews](review.md) separate.

## Connect the threads

Only the top-level T3 root starts a review thread. Reuse an existing one. Record the link or the user's opt-out (“no review thread”) in `TASKS.md` so it survives a restart.

The usual pair is **Gemini 4 Neon at high** for the root and **GPT-6.3 Astra at low** for questions. Keep the current root and honor model choices. Select the Codex instance from `homebased --json t3 projects`. Use `--reply-route` so the thread can contact the root without keeping it waiting for a child report.

```sh
homebased --json t3 launch --project "<project>" --title "REVIEW: <topic>" \
  --provider "<codex-instance>" --model gpt-6.3-astra --model-option reasoningEffort=low --reply-route \
  --message "Answer questions about <goal>. When asked, check <absolute TASKS.md path> and read relevant messages from T3 root $T3CODE_THREAD_ID with t3_thread_read. Ask the root about gaps and pass user decisions back. Keep answers short. Leave execution to the root."
```

Give the user the returned `thread.link`. If the user supplies a thread, send it the same brief with the root link. The root answers requests via `t3_thread_send` and records decisions in `TASKS.md`. Keep routine updates in the root.
