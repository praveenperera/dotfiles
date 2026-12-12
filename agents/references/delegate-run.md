# Agent run reference

CLI transports share one lightweight scratch directory and prompt contract. Transport references give the model flags and permission rules. Where the repository requires saved sessions, omit `--ephemeral` and `--no-session-persistence`.

## Run directory

Run from the repository root and put the prompt in `$delegate_dir/prompts/task.md`:

```sh
delegate_dir="_scratch/agent-runs/$(date +%Y%m%d-%H%M%S)-$$"
mkdir -p "$delegate_dir/prompts" "$delegate_dir/raw"
```

## Prompt contract

For a code review use only the [independent request](../skills/orchestrate/references/review.md#reviewer-request). For other tasks include these fields.

- **Mode:** `read-only analysis` or `implementation`
- **Objective & Success condition:** concrete outcome and how completion is checked
- **Owned / Excluded scope:** exact paths or responsibilities (for read-only runs: inspect only, edit nothing)
- **Evidence & Constraints:** relevant files/diffs/commands and forbidden actions
- **Verification:** exact checks to run (or read-only)
- **Operating rules:** read applicable `AGENTS.md`/`CLAUDE.md`; do the work yourself (no nested subagents unless granted); preserve unrelated changes; never commit, push, open/modify PRs, deploy, or change external state; submit >2m commands through `homebased` instead of waiting in the foreground.
- **Final report:** result against success condition, changed files, exact verification outcomes, and blockers/risks.

## Duration & postflight

- For runs expected to exceed two minutes, submit through `homebased` instead of waiting in the foreground or polling.
- After exit (even nonzero), inspect exit status, raw output, and `git status --short` / `git diff --stat`. Any repo mutation during a read-only run is a failure. For implementation, verify every edit stays inside owned scope and run required checks on the integrated tree—the agent's report is evidence, not proof.
