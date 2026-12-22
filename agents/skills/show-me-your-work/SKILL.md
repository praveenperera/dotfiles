---
name: show-me-your-work
description: Keep an append-only decision log with evidence for long, multi-phase, experimental, or unattended work. Use when the user wants a review trail, is away during work, or asks why a run changed direction. Skip short tasks without meaningful decisions.
disable-model-invocation: true
---

# Show me your work

Keep one append-only decision log that lets a reviewer reconstruct what changed, why, and what proved the result.

1. Append to `_scratch/decision-logs/<task-slug>.tsv` in the repository with [log.sh](scripts/log.sh), which creates the header and makes cells safe:

   ```sh
   <skill-dir>/scripts/log.sh <logfile> <phase> <decision> <why> <evidence> <result>
   ```

2. Add a row when the work chooses a path, accepts or rejects an experiment, completes a verified unit, changes direction or becomes blocked. Skip routine activity. Read [log format](references/log-format.md) for columns and result values, or use the [template](references/decision-log-template.tsv).
3. Evidence must resolve and support the row. An agent report is not proof. Correct a wrong decision with a new row, never by editing history.
4. At the end, compare the log with the actual diff, commands and artifacts. Add missing pivots or failed experiments, mark unresolved work, and remove rows that describe intentions without actions.
5. Return the log path, important decisions, unresolved results and completion evidence.

Do not publish or commit the log without authority. Remove private data first.
