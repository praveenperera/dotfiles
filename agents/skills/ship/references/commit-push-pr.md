# Commit, push and PR steps

When the plan has `pr`, never push the default branch. If HEAD is on it, create the task branch before the first commit or push with `git switch -c <branch>`, so any unpushed local commits move with it; when those commits are all this task's, point the local default branch back at its remote with `git branch -f <default> origin/<default>`.

## commit

Follow `$HOME/.agents/commit-message-guide.md` and the repo's commit rules. Stage only this task's files or hunks (never `git add -A` or `--no-verify`). Add a branch created for the PR to the manifest. Skip the step when there is nothing to commit.

## push

Push the branch with tracking. When the remote has moved, integrate with `git pull --rebase` only while every local commit is unpushed, and stop on a conflict.

When the plan has a `pre-push:` block, from the repo's `pre_push` setting, make every push attempt through `cmd ship push -- <git push args>`, such as `cmd ship push -- -u origin <branch>`, never a bare `git push`. It runs the listed checks from the checkout root, pushes only when each exits 0, and otherwise exits 1 with `nothing was pushed`; that is a failed step, so fix the cause and do not push another way. A retry after a rebase goes through it again, since the rebase made new commits. The repository's own pre-push hook still runs on that push and may repeat the same check; let it, since skipping it takes `--no-verify`.

## pr

Open the PR against the plan's `pr` target, as a draft when the plan says draft. For a fork, use `--repo <target> --head <owner>:<branch>`. Write the body as Markdown prose: what changed, why, the root cause for a fix, and how it was verified. When the plan has a `pr link:` line, do what it says.
