---
name: ship
description: "Run the repository's configured ship sequence (commit, push, PR, review, merge, deploy, clean) via cmd ship plan. Use on /ship, $ship, or direct requests to ship current work."
argument-hint: "[? | confirm | +step | -step | only step... | high | minor | major]"
---

# Ship

`/ship` carries the current work to the finish this repository uses. The sequence comes from [repos.toml](repos.toml), not from interpretation: never add, drop, or reorder a step the resolver did not put in the plan.

## Resolve the plan

Run the resolver from the repository root with the user's words passed as one argument. `<task>` is the branch name or a short slug of the work:

```sh
cmd ship plan --task <task> -- "$ARGUMENTS"
```

The same run saves the plan as `_scratch/ship/<task>/plan.json` and prints a `saved:` line, so do not run the resolver again for `--json`. Chain the read-only checks you need for the plan, such as `git status --short` and `git diff --stat`, onto that command.

- When it exits with `unknown word`, the words were a sentence or a typo rather than resolver words, such as `nice ship`, `looks good, no need to deploy`, or `delpoy`. Read what the user meant, translate it into resolver words (nothing at all for a plain "ship it"), and run the resolver once more with those. When the message asked to ship without `/ship`, skip the first run and translate it directly.
- On any other nonzero exit, or when the translated words fail too, report the error line and stop.
- Otherwise show the `ship:`, `plan:`, and any `skipped:` lines, then the concrete actions each step will take in this checkout: the branch, the files or hunks to commit, the PR target, the deploy commands with their placeholders filled, and what clean will remove. After a translation, also show how you read the request, such as `read "no need to deploy" as -deploy`. Then start in the same turn; the invocation is the go-ahead. In [away mode](../orchestrate/references/away.md), log the plan. If any rule below requires user input, defer shipping and record the decision for their return.
- Stop and wait for the go-ahead instead when the output has `confirm: wait for go-ahead`, from the `confirm` word, when you are not confident how to translate the request, or when the plan is not obvious for the work, as in the cases below. Put every question in the same message as the plan, and start once they are answered.
- Ask instead of assuming when the repository is new to the table, which the `ship:` line shows as `default fallback` or `external fallback`. Ask which steps it should use and what deploy means there, and offer to add its entry to [repos.toml](repos.toml) before running.
- Also ask when anything is unclear: which changes belong to this task, such as unrelated edits or unpushed commits you cannot attribute; a placeholder the notes don't settle; or a plan that looks wrong for the work, such as a deploy for a docs-only change.
- Record finished steps only before the turn ends to wait for a wake-up, such as a PR watch or a homebased task: chain `cmd ship plan --task <task> --done <step>...` onto the last command before the wait, and resume from the saved plan's `done` list when the thread wakes. A run that finishes in one turn records nothing.

Words: a bare or `+` step adds it, `-step` removes it, `only` replaces the default with the steps that follow, `high` or `xhigh` sets the Sol effort, `patch`, `minor`, or `major` sets the bump, `confirm` waits for the go-ahead before starting, and `?` reports status without changing anything. The resolver also accepts dictation variants such as "soul", "reptile", and "XI", and `s` or `set` for `settle`.

## Authorization

Invoking `/ship`, or a message that directly asks to ship this work, is explicit authorization for every step in its resolved plan, including merge, deploy, and publish, once any open questions are answered and, with `confirm`, the user gives the go-ahead. This also applies in away mode. It authorizes nothing else: no force-push, history rewrite, or `--no-verify`; no step the plan lacks; and no deletion of anything this run did not create.

## Status mode

When the plan's mode is `status`, change nothing and ask nothing. Report what is unfinished:

- unticked items in this task's `_scratch/*/TASKS.md`
- uncommitted changes in this task's files and unpushed commits
- the PR's state, Greptile score, unresolved threads, and CI
- whether the pushed commit was deployed, marking it unverified when nothing in this session shows it

End with the exact `/ship` command that would finish the work, or say that nothing is left.

## Track what this run creates

Append one line per created item to `_scratch/ship/<task>/created.txt` as `<kind> <value>`, in the same command that creates the item, such as `git switch -c <branch> && echo "branch <branch>" >> _scratch/ship/<task>/created.txt`, not as a separate call. Kinds: `worktree`, `branch`, `remote-branch`, `scratch`, `tmp`, `process`, `monitor`, `homebased-task`, `container`, `image`, `preview`. The clean step deletes only what this manifest lists. Add items this task created before `/ship` was invoked, such as its worktree, branch, and `_scratch/<task>/`, when the conversation shows that this task created them; append those in the first command of the run.

## Steps

Run the plan's steps in order. When a step fails, stop: report the failure with its output, skip `clean` for worktrees and branches, still stop the processes this run started, and do not settle.

When the plan has `pr`, never push the default branch. If HEAD is on it, create the task branch before the first commit or push with `git switch -c <branch>`, so any unpushed local commits move with it; when those commits are all this task's, point the local default branch back at its remote with `git branch -f <default> origin/<default>`.

### sol

Reuse a prior review only if it satisfies the plan's Sol requirement and returned a clean verdict in this run on the same base and head with no changes since. An Opus or Neon review alone cannot satisfy a required Sol step. Cite the model, effort, head SHA and report location. When the user asks for a fresh review, run one anyway.

Otherwise, review the change against the merge base of the default branch, including uncommitted work, with GPT-6.1 Sol at the plan's effort in a fresh read-only session. Use the [independent request](../orchestrate/references/review.md#reviewer-request) and the plan's `sol via:` transport. Run `delegate_task` with model `gpt-6.1-sol`, or use `codex exec` from [codex-cli.md](../../references/codex-cli.md) through [homebased](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/SKILL.md) when it will run long.

Fix the actionable findings, which are correctness, security, data-loss, and maintainability problems; drop style preferences and speculation. Run the repository's checks, then run a delta review of the fixes and the behavior they touch, not a second full review. Run a broader review only when the fixes changed the design. When the delta review still has actionable findings, stop and report them.

### commit

Follow `$HOME/.agents/commit-message-guide.md` and the repo's commit rules. Stage only this task's files or hunks (never `git add -A` or `--no-verify`). Add a branch created for the PR to the manifest. Skip the step when there is nothing to commit.

### push

Push the branch with tracking. When the remote has moved, integrate with `git pull --rebase` only while every local commit is unpushed, and stop on a conflict.

When the plan has a `pre-push:` block, from the repo's `pre_push` setting, make every push attempt through `cmd ship push -- <git push args>`, such as `cmd ship push -- -u origin <branch>`, never a bare `git push`. It runs the listed checks from the checkout root, pushes only when each exits 0, and otherwise exits 1 with `nothing was pushed`; that is a failed step, so fix the cause and do not push another way. A retry after a rebase goes through it again, since the rebase made new commits. The repository's own pre-push hook still runs on that push and may repeat the same check; let it, since skipping it takes `--no-verify`.

### pr

Open the PR against the plan's `pr` target, as a draft when the plan says draft. For a fork, use `--repo <target> --head <owner>:<branch>`. Write the body as Markdown prose: what changed, why, the root cause for a fix, and how it was verified. When the plan has a `pr link:` line, do what it says.

### greptile

Pass when all of these hold for the PR's current head commit:

- Greptile's latest summary comment for that commit shows `Confidence Score: 5/5`
- `prc <pr> --compact --code-only --unresolved-only` lists no threads
- required CI checks pass

Until it passes, address each comment with [gh-address-comments](../gh-address-comments/SKILL.md), reply on its thread, push, and comment `@greptileai review` unless a review of the new head is already running. Allow at most 3 such rounds; then stop and report what remains.

To wait, submit `homebased --json task run --name "CI for #<n>" --timeout 12h -- cmd ship watch-pr <n> --greptile` through [homebased](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/SKILL.md), chaining `--done` for the finished steps onto it, then wait as the plan's `wait:` line says. It waits for CI and for Greptile's review of the head commit, prints one line, and exits non-zero unless CI passed with 5/5. CI counts as done only after every check and Actions run on the head has stayed finished for a minute, so a rerun job is not missed, and CI is read again if a score arrives after a wait. In a repository with workflow files, CI has not started until a pull request Actions run appears on the head, so another app's early status, such as CodeRabbit's, or a push run from before the PR opened cannot pass it; after 10 minutes without one, another Actions run on the head, such as a push run, decides once it has stayed finished for a minute, and with no Actions run at all the watch fails with `no CI run`, since a commit no workflow ran on has no CI result even when another app's checks passed. Once CI settles, Greptile has 10 minutes to return a score for the head commit. This limit includes requests and retries. A timeout fails the watch. The task’s `--timeout` limits the overall wait. Read the line with `homebased task log <id> --tail 5` and resume from `plan.json`. Do not use T3's `watch_pull_request`, which wakes the thread for every bot comment, or poll in the turn.

### merge

Merge only after the greptile step passed, when it is in the plan, and required CI is green: `gh pr merge <n> --squash --match-head-commit <sha>`. Leave out `--delete-branch`, which fails in a worktree; clean deletes the branches. Then run `git pull --ff-only` in the main checkout, the first entry of `git worktree list`, and stop when it is not on the default branch or the pull fails.

### deploy and publish

Run the plan's commands in order from the repository root: the main checkout after a merge, otherwise the current checkout. Fill each remaining placeholder, such as `<item>`, `<next>`, `<site>`, or `<version>`, from the plan's notes and the repository; never run a command with a placeholder left in it. Run a long command, such as a release watch, a fleet update, or a test suite, as a [homebased](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/SKILL.md) task workload, as the configured `cmd ship watch-run` steps already are, and wait as the plan's `wait:` line says. End the turn after submitting, and run the next command only after the event arrives and `homebased task log <id> --tail 5` shows success. Verify the result the commands promise, such as a healthy service, a finished release run, or the new installed version. `cmd ship watch-run` waits through a job held for an environment approval, and its result line names the run attempt that ended. If the run now shows a newer attempt, it was rerun after that result, so watch it again rather than reading the new attempt's queued jobs as the failure.

### clean

Remove each manifest item that is still present, then the manifest:

- **Worktree and branch:** remove a worktree with `git worktree remove` only when it has no uncommitted or untracked changes, and leave one you are standing in by changing to the main checkout first. Delete a branch with `git branch -d`, which succeeds only when its commits are on the default branch. After a squash merge, the branch counts as merged only when `gh pr view <n> --json state,headRefOid` shows `MERGED` and `headRefOid` equals the local branch tip; then `git branch -D` is allowed, and `git push origin --delete <branch>` removes the remote branch. Never use `--force` or `-D` in any other case. While the PR is open, keep both.
- **Scratch:** before deleting `_scratch/<task>/` and `_scratch/ship/<task>/`, move anything the final report links to into `~/code/private-workbench/ops/<repo>/ship/<task>/`.
- **Processes and services:** stop dev servers, background shells, and homebased tasks/services this run started that are still running, and close the previews it opened.
- **Containers and images:** remove the ones built only for testing.

Never touch stashes, other agents' worktrees or scratch, or anything not in the manifest. List anything you kept, with the reason.

### settle

Opt-in: no repository includes it by default, so it runs only when the user asks for it, with `+settle` (or `+s` or `+set`) or a clear request such as "and settle this thread". The resolver drops it outside a T3 thread and prints `skipped: settle`; report that. Otherwise, only when every earlier step succeeded and nothing needs the user, call `t3_thread_organize` with `action: "settle"` and no `threadId` as the last tool call of the turn. T3 applies it when the turn ends.

## Report

List anything that needs the user first, then: the plan line, each step's result with its evidence (commit, PR URL, Greptile score, release or deploy check), what clean removed and kept, and where moved notes went.

## Change a repository's default

Edit [repos.toml](repos.toml), then run `cmd ship plan --check`. It reads the table in `~/code/dotfiles`, so pass `--config agents/skills/ship/repos.toml` when you edited it in another checkout, such as a worktree. The resolver lives in the dotfiles `cmd` crate, at `cmd/src/cmd/ship/plan.rs`; after changing it, run `cargo test` in `cmd/`, which also validates the checked-in repos.toml. When `/ship` runs in a repository without an entry, ask for its steps and add the entry before running.
