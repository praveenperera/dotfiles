---
name: "gh-fix-ci"
description: "Diagnose or fix failing GitHub Actions checks on a PR via cmd ship ci-failures; report external checks without repairing them."
---

# GitHub Actions CI fix

A request to fix CI authorizes diagnosis, scoped local repairs and relevant local checks. A diagnosis-only request does not authorize edits. Keep commits, pushes and workflow reruns within existing authorization.

1. Run `cmd ship ci-failures <number-or-url>` (alias `cmd sh cif`). For the current branch, resolve the PR with `gh pr view --json number,url`. Read [logs](references/logs.md) for flags, result statuses, or missing logs. Exit `1` means a check failed.
2. Report failing checks, run URLs, short log snippets, external checks and missing logs. For `external` checks, report `detailsUrl` only and do not attempt repairs. Say so before editing if a failure is clearly unrelated to the diff.
3. When authorized, apply a focused fix that preserves unrelated changes and run relevant local checks. Report which revision each result covers and what stays unverified until hosted CI runs.

When a job times out or runs out of memory or disk, or before changing a runner's size, find the slow step in each shard and read [runner size](references/runner-size.md).
