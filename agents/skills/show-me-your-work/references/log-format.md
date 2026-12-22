# Log format

## Columns

The columns are:

- `ts`: UTC timestamp
- `phase`: the work phase or experiment
- `decision`: the selected action or conclusion
- `why`: the concrete reason
- `evidence`: a resolvable path, command result, commit, pull request, trace, or screenshot
- `result`: a verified outcome or an explicit open state

Use [log.sh](../scripts/log.sh) to append a safe row:

```sh
<skill-dir>/scripts/log.sh <logfile> <phase> <decision> <why> <evidence> <result>
```

The helper removes tabs and line breaks from cells and prevents spreadsheet formula execution.

## What to log

Add one row when the work chooses a path, accepts or rejects an experiment, completes a verified unit, changes direction, or becomes blocked. Do not log routine file reads, commands, or commentary.

Use these result values when they fit:

- `verified`
- `not verified`
- `inconclusive`
- `reverted`
- `blocked`
- `open`

Append a correcting row when an earlier decision was wrong. Do not edit history to make the run look cleaner.

## Evidence

Each evidence cell must resolve and support the row. Prefer evidence created by repeatable scripts or normal repository checks. An agent report is not proof of the artifact it describes.

Keep the log under `_scratch/` by default. If the user asks for a committed or shared audit trail, move or copy the completed log to a suitable tracked project location after removing private data. Do not publish or commit it without the required authority.
