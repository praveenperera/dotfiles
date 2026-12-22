# Inspect checks and logs

Flags: `--json`, `--repo owner/name`, `--max-lines 200`, `--context 40`. The token comes from `GITHUB_TOKEN`, `GH_TOKEN`, or `gh auth token`.

Run `cmd ship ci-failures <number-or-url>`. It inspects the head commit's completed failing checks (ignoring superseded workflow runs and other PRs on the same commit), pulls each failed Actions job's log, and centers the snippet on the last `##[error]` or failure marker. It exits `1` when any check failed and `0` otherwise.
- Result statuses: `ok` (`logSnippet` + `logTail`), `external` (non-Actions check: report `detailsUrl` only, do not attempt repairs), `log_unavailable`, `no_jobs` (e.g., invalid workflow file). `pending` lists checks still running.
- Manual fallback if needed: `gh pr checks <pr> --json name,state,bucket,link,startedAt,completedAt,workflow`, then `gh run view <run_id> --log` (or `gh api "/repos/<owner>/<repo>/actions/jobs/<job_id>/logs"` while in progress).
