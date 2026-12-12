# Model results for long runs

For runs expected to last at least an hour, the root starts `model-results.tsv` in the run directory from the [TSV header](results.tsv). Skip this for short runs. If a run crosses an hour unexpectedly, start then using evidence already in the state file and reports.

## Record outcomes

Add one row per implementation attempt from normal reports. Use a stable domain such as `compiler` or `ci`. Keep the task key across handoffs. Update the same task and child thread row on resume. A new owner gets a new row.

- Record actual models and efforts, reviewers in order, substantive correction rounds and elapsed seconds from launch to first implementation and to the outcome, including checks, reviews and fixes.
- Use `verified` only after required checks and reviews pass. Other outcomes are `handoff`, `blocked`, `failed` or `cancelled`. Mark missing evidence `unknown`. Distinguish missing reviews from `none` required. Note external delays and link evidence. Omit secrets.

## Decide once

At the first normal update at or after one hour from the original start, check **only this run**. Compare similar work by verified results, regressions, rework and total time. Discount external waits. Keep the current choice if evidence is weak. If a change would help, use the [routing rules](agents.md#when-progress-stalls). Record the decision and reason in `TASKS.md` and mark the check done, even if nothing changed.

Keep recording outcomes. On resume, preserve the original check time and skip a completed check. Do not poll, start another agent or schedule a timer. Review the log again or compare earlier runs only on request.

## Save for later

At close, save the log once in `~/code/private-workbench/ops/<project>/orchestrate/<run-id>.tsv` using the root thread ID and original start date as the run ID. Follow workbench commit rules. Record the saved path in `TASKS.md`. If the workbench is unavailable, preserve and report the local copy.
