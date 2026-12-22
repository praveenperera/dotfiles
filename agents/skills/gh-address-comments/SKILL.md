---
name: gh-address-comments
description: Use prc to inspect unresolved GitHub PR review comments and requested changes, then apply selected fixes.
---

# GitHub PR comment handler

1. Resolve the PR from a number, URL or `owner/repo <number>`. For the current branch, use `gh pr view --json number,url`. If `gh` auth fails, ask the user to run `gh auth login`, and never pass a token flag.
2. Fetch active code threads with `prc <url-or-number> --compact --code-only --unresolved-only` (`prc OWNER/REPO <number> ...` for another repository). Drop `--unresolved-only` for all code threads, and `--code-only` too for the conversation and reviews. Triage unresolved outdated threads instead of discarding them.
3. Group threads by file or behavior. Separate change requests from informational comments, approvals, resolved threads and duplicates.
4. For an inspect-only request, stop and report numbered threads with state, author and `path:line`. If asked to fix without "fix everything", show that list and ask which to address.
5. Surface conflicting comments or behavioral regressions before editing. Fix locally, keep each edit traceable to its thread, and run relevant checks. When a comment asks for explanation, draft the reply instead of changing code.
6. List addressed threads, open or ambiguous ones, and check results.

`prc` is read-only. Do not reply on GitHub, resolve threads or submit a review unless explicitly asked.
