# Claude delegation

## Select the model and transport

Use `claude-opus-5-6` for Opus. Select the effort from [the model guide](../skills/orchestrate/references/agents.md#default-routing). For a native Agent call other than a fork, set `model` and `effort` on the call. Use the CLI when the task needs a separate session or CLI permission controls. Do not use Fable unless the user names it.

Check the installed CLI before using its flags:

```sh
claude --version
claude --help
claude auth status
```

Use the run directory, prompt contract, and postflight capture in [delegate-run.md](delegate-run.md). Capture model identity, result, exit status, and repository state. Do not configure a fallback model or silently accept a different model after a refusal or availability failure.

## Read-only review

Write the task to `$delegate_dir/prompts/task.md` before starting print mode. For an Opus review, use the [independent request](../skills/orchestrate/references/review.md#reviewer-request) at `high`.

```sh
claude -p --model claude-opus-5-6 --effort high \
  --permission-mode plan \
  --permission-prompts none \
  --disallowedTools 'Edit,Write,NotebookEdit,Agent,Task' \
  --no-session-persistence \
  --output-format json \
  < "$delegate_dir/prompts/task.md" \
  > "$delegate_dir/raw/result.json" \
  2> "$delegate_dir/raw/stderr.txt"
delegate_exit_status=$?
printf '%s\n' "$delegate_exit_status" > "$delegate_dir/raw/exit-status.txt"
```

Run from the repository directory. Add only necessary context directories with `--add-dir`. Plan mode and tool denies are permission controls, not a proof of OS-level isolation. Keep the task read-only, inspect the effective tool permissions, and check the resulting repository state.

## Scoped implementation

Use a native writer with explicit owned paths when available. For CLI implementation, adapt the review command: use Opus at the effort from the model guide, use `--permission-mode acceptEdits`, remove the edit-tool denies, and retain `Agent,Task` denies plus `--permission-prompts none`. Allow only the specific local verification commands needed by the task through the installed permission controls. Do not use permission-bypass flags to avoid a headless prompt.

Keep commits, staging, publication, messages, external writes, and nested delegation outside the worker's scope, unless the brief grants them, such as one review of the worker's change. If a needed command is denied, report the exact command; the root can run an already-authorized check or adjust the scoped invocation. Do not change global permissions.

Inspect the diff and exact model identity before accepting the result. Complete required checks on the integrated code without repeating reliable checks on unchanged code. A final message or zero process exit alone does not establish completion.
