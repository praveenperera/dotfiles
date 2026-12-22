# Resolve the plan

Run the resolver from the repository root with the user's words passed as one argument. `<task>` is the branch name or a short slug of the work:

```sh
cmd ship plan --task <task> -- "$ARGUMENTS"
```

The same run saves the plan as `_scratch/ship/<task>/plan.json` and prints a `saved:` line, so do not run the resolver again for `--json`. Chain the read-only checks you need for the plan, such as `git status --short` and `git diff --stat`, onto that command.

- When it exits with `unknown word`, the words were a sentence or a typo rather than resolver words, such as `nice ship`, `looks good, no need to deploy`, or `delpoy`. Read what the user meant, translate it into resolver words (nothing at all for a plain "ship it"), and run the resolver once more with those. When the message asked to ship without `/ship`, skip the first run and translate it directly.
- On any other nonzero exit, or when the translated words fail too, report the error line and stop.
- Otherwise show the `ship:`, `plan:`, and any `skipped:` lines, then the concrete actions each step will take in this checkout: the branch, the files or hunks to commit, the PR target, the deploy commands with their placeholders filled, and what clean will remove. After a translation, also show how you read the request, such as `read "no need to deploy" as -deploy`. Then start in the same turn; the invocation is the go-ahead. In [away mode](../../orchestrate/references/away.md), log the plan. If any rule here or in a step requires user input, defer shipping and record the decision for their return.
- Stop and wait for the go-ahead instead when the output has `confirm: wait for go-ahead`, from the `confirm` word, when you are not confident how to translate the request, or when the plan is not obvious for the work, as in the cases below. Put every question in the same message as the plan, and start once they are answered.
- Ask instead of assuming when the repository is new to the table, which the `ship:` line shows as `default fallback` or `external fallback`. Ask which steps it should use and what deploy means there, and offer to add its entry to [repos.toml](../repos.toml) before running.
- Also ask when anything is unclear: which changes belong to this task, such as unrelated edits or unpushed commits you cannot attribute; a placeholder the notes don't settle; or a plan that looks wrong for the work, such as a deploy for a docs-only change.
- Record finished steps only before the turn ends to wait for a wake-up, such as a PR watch or a homebased task: chain `cmd ship plan --task <task> --done <step>...` onto the last command before the wait, and resume from the saved plan's `done` list when the thread wakes. A run that finishes in one turn records nothing.

Words: a bare or `+` step adds it, `-step` removes it, `only` replaces the default with the steps that follow, `high` or `xhigh` sets the Sol effort, `patch`, `minor`, or `major` sets the bump, `confirm` waits for the go-ahead before starting, and `?` reports status without changing anything. The resolver also accepts dictation variants such as "soul", "reptile", and "XI", and `s` or `set` for `settle`.
