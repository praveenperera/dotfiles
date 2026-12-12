# Model results

The root keeps a private log at `~/code/private-workbench/ops/<project>/orchestrate/<domain>.tsv`. Use the project's existing name and a stable area such as `compiler`, `sync` or `ci`. Reuse the same file across runs.

## Choose

Read recent rows for similar tasks before the first assignment in an area and before changing models. Start with Astra `medium` by default. Use the evidence to decide whether more effort or another model could help with the current problem. Honor explicit choices.

Compare verified outcomes, regressions, correction rounds and total time through checks and review. Group by actual model versions, efforts and reviewer sequence. Keep different tasks, review requirements and handoffs distinct. Include failures in counts. Exclude unknown times from timing summaries and state the sample size. Treat sparse or unmatched results as clues.

## Record

Create the file from the [TSV header](results.tsv) on first use. Only the root writes it. Record one row per implementation attempt when accepted, handed off, stopped or abandoned. Use a stable task key across handoffs. Update the same task and child thread row on resume or a later confirmed regression. A new implementer gets a new row.

- Use the actual model, effort and ordered reviews, for example `claude-opus-5-5/high,gpt-6.1-sol/xhigh`. Use `missing` for outstanding required reviews and `none` if no review was required.
- Count substantive correction rounds. Measure elapsed seconds from launch to first implementation and from launch to the outcome, including reviews and fixes. Record major external waits in the note. Use `unknown` for missing evidence.
- Use `verified` only after required checks and reviews pass. Other outcomes are `handoff`, `blocked`, `failed` or `cancelled`. Link the evidence by revision or report. Keep notes short, single-line and free of secrets.

Follow the workbench's commit rules. If unavailable, keep pending rows in the run directory and record their path in `TASKS.md` for later import by key. Keep results out of the project and reviewer prompts.
