# Status

Use this format in order for every status update:

1. **Bottom line:** one or two sentences on whether we are getting what we set out to do. If the honest answer is "unlikely" or "no", say that first.
2. **Goals:** one line per Goals row: on track, at risk, or off track; what changed since the last status; the next check that decides it.
3. **Needs you:** each decision with options and a recommendation, or "nothing".
4. **Details:** Done (% from the state file's progress formula); Left (each open item with owner and next step); Time left (finish estimate and slack against any deadline); Issues (blockers, failures, stalls); workstream notes only when they move a goal, naming it (other work stays in the state file or journal).

Rules:

- Parts 1 to 3 must stand alone in about ten lines for someone not following the run: no job ids, thread ids, SHAs, internal code names, or parameter values unless the user uses them. No closing "what this means" section.
- For a "quick update" or "TLDR", give parts 1 to 3 and one line offering the details.
- Every update, milestone ping, and report page opens with what changed for us in plain English (what we now keep, cut, speed up, or stop spending on, and how it moves odds or timeline), with supporting numbers after.
- Report pages show the current verdict, overwritten as results land, never a running log. Keep per-item drill-downs out or inside a collapsed `<details>` unless asked.
- On every status, update Standing in the Goals table and replace the Latest block in the state file.
