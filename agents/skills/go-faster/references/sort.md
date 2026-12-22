# Sort the rules

1. **The user asked for it.** A user message, or the user's own edit, asks for it. Keep it and word it once. If you can't find the request, it doesn't count, unless it guards secrets, account safety, or data loss. Then keep it and list it under "needs the user".
2. **Code enforces it.** A guard, test, type, lint, or hard failure already blocks the mistake. Replace the prose with a one-line pointer to that code.
3. **An incident backs it.** A note or commit records a real bug or loss that the rule would have stopped. Keep one copy, scoped to the case that went wrong rather than to every edit.
4. **Everything else:** speculative, process-only, session-scoped, or a copy. Delete it.

Also fix these:

- **Copies.** Keep one canonical copy, in the repository that owns the code or ops. Elsewhere, leave a one-line pointer only where readers would not otherwise load the canonical file.
- **Rules that contradict each other, or read as if they do.** Reword them into one.
- **Scheduled audits.** Never remove an audit's mandate or checks; the user sets those up. Only trim the rules an audit prompt copies from elsewhere, and replace them with a pointer.
- **Gates that fire on every edit** when the incident behind them needed one check per change set.
