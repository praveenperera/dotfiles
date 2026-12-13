---
name: "gh-fix-ci"
description: "Diagnose or fix failing GitHub Actions checks on a PR via cmd ship ci-failures; report external checks without repairing them."
---

# GitHub Actions CI Fix

Use `cmd ship ci-failures` (alias `cmd sh cif`) to inspect failing GitHub Actions checks on a PR and extract log snippets. It reads its token from `GITHUB_TOKEN`, `GH_TOKEN`, or `gh auth token`.

A request to fix CI authorizes diagnosis, scoped local repairs, and relevant local checks; a diagnosis-only request does not authorize edits. Keep commits, pushes, and workflow reruns within existing authorization.

## Quick start

For a slow job, find the slow step before increasing the runner size. In an authorized Linux run, consider running `cloudlease cpu --seconds 30` alongside the work in that step with Cloudlease 0.3.1 or later. Without a lease, the check stays local. Use `--no-save` to skip lease access.

On a Cloudlease runner that already permits passwordless sudo and has a verified, root-owned Cloudlease 0.3.1 or later installed, use `sudo -n /usr/local/bin/cloudlease cpu --seconds 30` for the sampler only so it can save automatically. The CLI never invokes sudo. Never run the build or a binary from the checkout as root. Leave lease permissions unchanged.

Read the report in the job log. Check each shard separately. Compare time, peak RAM and cost on the same input. See the [optional sizing check](../cloud-machines/SKILL.md#size-a-pool-or-github-actions-runner) for examples and saved results.

- `cmd ship ci-failures <number-or-url>` (or resolve the current branch PR with `gh pr view --json number,url`)
- Flags: `--json`, `--repo owner/name`, `--max-lines 200`, `--context 40`

## Workflow

1. **Inspect failing checks:** Run `cmd ship ci-failures <number-or-url>`. It inspects the head commit's completed failing checks (ignoring superseded workflow runs and other PRs on the same commit), pulls each failed Actions job's log, and centers the snippet on the last `##[error]` or failure marker. It exits `1` when any check failed and `0` otherwise.
   - Result statuses: `ok` (`logSnippet` + `logTail`), `external` (non-Actions check: report `detailsUrl` only, do not attempt repairs), `log_unavailable`, `no_jobs` (e.g., invalid workflow file). `pending` lists checks still running.
   - Manual fallback if needed: `gh pr checks <pr> --json name,state,bucket,link,startedAt,completedAt,workflow`, then `gh run view <run_id> --log` (or `gh api "/repos/<owner>/<repo>/actions/jobs/<job_id>/logs"` while in progress).
2. **Summarize failures:** Report failing check names, run URLs, concise log snippets, any external checks, and any missing logs. If a failure is clearly unrelated to the local diff, say so before editing.
3. **Fix & verify (when authorized):** Apply a focused local fix preserving unrelated changes, run relevant local checks, and report which revision each result covers plus what remains unverified until hosted CI runs.
