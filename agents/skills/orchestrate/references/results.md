# Model results for long runs

For runs expected to last at least an hour, the root starts `model-results.tsv` in the run directory from the [TSV header](results.tsv). Skip this for short runs. If a run crosses an hour unexpectedly, start then using evidence already in the state file and reports.

## Record outcomes

**Keep logging cheap.** Use only the state file and reports already in hand. Write one short row per implementation attempt. Mark gaps `unknown`. Never fetch transcripts, request extra reports or analyze performance just to fill a row.

Keep the domain and task key across handoffs. Update the same task and child thread row on resume. A new owner gets a new row.

- Record actual models and efforts, reviewers in order, substantive correction rounds and elapsed seconds from launch to first implementation and to the outcome, including checks, reviews and fixes.
- Count a substantive correction against the original attempt even if the root applies the fix. Count each round once. A verified result can still have required corrections.
- Use `verified` only after required checks and reviews pass. Other outcomes are `handoff`, `blocked`, `failed` or `cancelled`. Distinguish missing reviews from `none` required. Note external delays and link evidence. Omit secrets.

## Decide once

At the first normal update after one hour, scan this run's recent rows for repeated failures or rework. Keep the current choice unless the evidence supports a [change](agents.md#when-progress-stalls). Record the decision and reason in one line in `TASKS.md` and mark the check done.

Keep logging after the check. Preserve its status on resume. Do not poll, start another agent or schedule a timer. Save the log at close without a performance report. Analyze results in depth or compare runs only on request.

## Save for later

At close, save the log once in `~/code/private-workbench/ops/<project>/orchestrate/<run-id>.tsv` using the root thread ID and original start date as the run ID. Follow workbench commit rules. Record the saved path in `TASKS.md`. If the workbench is unavailable, preserve and report the local copy.
