# Codex CLI delegation reference

This reference covers read-only reviews and second opinions with `codex exec`. For Astra implementation under `orchestrate`, use the [child thread instructions](../../orchestrate/references/briefs.md).

## Preflight

Confirm the installed CLI, authentication, model availability, and exact flags instead of relying on memory:

```sh
command -v codex
codex --version
codex login status
codex exec --help
codex debug models | rg 'gpt-6.1-sol|gpt-6.3-astra'
```

Do not modify login or global configuration automatically. If authentication or the requested model is unavailable, report the exact failure.

## Run a fresh read-only session

Use the run directory and postflight capture in [delegate-run.md](delegate-run.md). Use the model and effort for the current review round. For an Astra second opinion, use `low` for a focused question and `high` for a broad or high-risk one.

```sh
delegate_model=gpt-6.1-sol   # or gpt-6.3-astra
delegate_effort=xhigh        # Astra: low or high
codex --ask-for-approval never exec \
  --cd "$PWD" \
  --sandbox read-only \
  --ephemeral \
  --model "$delegate_model" \
  --config "model_reasoning_effort=\"$delegate_effort\"" \
  --output-last-message "$delegate_dir/raw/final.md" \
  - \
  < "$delegate_dir/prompts/task.md" \
  > "$delegate_dir/raw/stdout.txt" \
  2> "$delegate_dir/raw/stderr.txt"
delegate_exit_status=$?
printf '%s\n' "$delegate_exit_status" > "$delegate_dir/raw/exit-status.txt"
```

Add `--json` only when the event stream is useful; `--output-last-message` already captures the final natural-language report. Do not use a priority service tier unless the user explicitly requested it.

For reviews use the [independent request](review.md#reviewer-request). For a second opinion give Astra the goal, options and evidence. The root keeps the decision. Resume a session only for work that needs continuity and was intentionally persisted.
