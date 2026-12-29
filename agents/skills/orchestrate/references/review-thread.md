# Review thread

Use one quiet T3 thread for questions and decisions. Keep [independent code reviews](review.md) separate.

## Review thread rules

- Read this file first and again after every compaction.
- Answer questions about the run briefly using the run's `TASKS.md` and `t3_thread_read` on the root thread.
- Contact the root only via `t3_thread_send`, never `homebased message send` (which injects raw `HOMEBASED_MESSAGE` JSON).
- Ask the root about gaps, pass user decisions back, and treat “fix this” or “start the work” as requests to forward to the root for assignment to child threads. When forwarding directives, tell the root no reply to the review thread is needed unless blocked.
- Never execute the work yourself or start child threads. Start read-only research subagents only when the user explicitly asks you to do so.

## Connect the threads

Only the top-level T3 root starts a review thread. Reuse an existing one. Always keep the review thread on the **same machine** as the root (omit `--machine`), so T3's `t3_thread_read` and `t3_thread_send` work directly in both directions without needing Homebased messages between them. Record the link or the user's opt-out (“no review thread”) in `TASKS.md` so it survives a restart.

The usual pair is **Gemini 4 Neon at high** for the root and **GPT-6.3 Astra at low** for questions. Keep the current root and honor model choices. Select the Codex instance from `homebased --json t3 projects`. Omit `--child` and `--reply-route` so the root does not wait on a child report and Homebased does not append `homebased message send` instructions.

```sh
homebased --json t3 launch --project "<project>" --title "REVIEW: <topic>" \
  --provider "<codex-instance>" --model gpt-6.3-astra --model-option reasoningEffort=low \
  --message "Read ~/.agents/skills/orchestrate/references/review-thread.md first and after every compaction, and follow its review thread rules. Goal: <goal>. State file: <absolute TASKS.md path>. Root thread: $T3CODE_THREAD_ID."
```

When you open or reuse the review thread, record it in the Owners table and set its [175k context watch](context-watches.md) from the root. Record the watch ID and limit in Operations. The root must receive all Homebased watch notices. Only the compaction message should appear in the review thread.

Give the user the returned `thread.link`. If the user supplies a thread, send it the same brief with the root link. Never use `homebased message send` in either direction between the root and the review thread, because it injects raw `HOMEBASED_MESSAGE` JSON into the conversation. Do not reply to confirm forwarded directives or post routine status updates; act on them and record decisions and state in `TASKS.md`. Message the review thread only via `t3_thread_send`, and only when answering an explicit open question or escalating a block or decision that needs the user.
