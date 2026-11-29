---
name: gh-address-comments
description: Inspect unresolved GitHub PR review threads via prc and implement selected fixes. Use when checking PR comments, requested changes, or addressing review feedback.
---

# GitHub PR Comment Handler

Inspect GitHub pull request review threads with `prc` and implement selected fixes locally.

## Workflow

1. **Resolve the PR:** Use the given PR number, URL, or `owner/repo <number>`. For the current branch, resolve it with `gh pr view --json number,url`. If `gh` auth fails, ask the user to run `gh auth login`.
2. **Fetch thread-aware review context with `prc`:**
   - Full compact summary (conversation + reviews + inline threads): `prc <url-or-number> --compact`
   - Code threads only: `prc <url-or-number> --compact --code-only`
   - Active unresolved code threads (default for fixing): `prc <url-or-number> --compact --code-only --unresolved-only`
   - Separate repo scope: `prc OWNER/REPO <number> --compact --code-only --unresolved-only`
   - Rely on configured `gh` auth (never pass a token flag). Treat unresolved outdated threads as needing triage rather than silently discarding them.
3. **Cluster actionable threads:** Group by file or behavior area; separate actionable change requests from informational comments, approvals, resolved threads, and duplicates.
4. **Confirm scope if needed:** If the user asked only to inspect, stop and report the numbered threads with state, author, and `path:line` anchors. If they asked to fix without saying "fix everything", present the numbered list and ask which to address.
5. **Implement locally:** Keep each edit traceable to its thread. If a comment asks for explanation rather than code, draft the reply instead of forcing a code change. Run relevant checks.
6. **Summarize:** List addressed threads, intentionally open/ambiguous threads, and verification results.

## Write Safety

- `prc` is read-only. Do not reply on GitHub, resolve review threads, or submit a review unless explicitly asked.
- Surface conflicting comments or behavioral regressions before editing.
