# Greptile and merge steps

## greptile

Pass when all of these hold for the PR's current head commit:

- Greptile's latest summary comment for that commit shows `Confidence Score: 5/5`
- `prc <pr> --compact --code-only --unresolved-only` lists no threads
- required CI checks pass

Until it passes, address each comment with [gh-address-comments](../../gh-address-comments/SKILL.md), reply on its thread, push, and comment `@greptileai review` unless a review of the new head is already running. Allow at most 3 such rounds; then stop and report what remains.

To wait, submit `homebased --json task run --name "CI for #<n>" --timeout 12h -- cmd ship watch-pr <n> --greptile` through [homebased](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/SKILL.md), chaining `--done` for the finished steps onto it, then wait as the plan's `wait:` line says. It waits for CI and for Greptile's review of the head commit, prints one line, and exits non-zero unless CI passed with 5/5. CI counts as done only after every check and Actions run on the head has stayed finished for a minute, so a rerun job is not missed, and CI is read again if a score arrives after a wait. In a repository with workflow files, CI has not started until a pull request Actions run appears on the head, so another app's early status, such as CodeRabbit's, or a push run from before the PR opened cannot pass it; after 10 minutes without one, another Actions run on the head, such as a push run, decides once it has stayed finished for a minute, and with no Actions run at all the watch fails with `no CI run`, since a commit no workflow ran on has no CI result even when another app's checks passed. Once CI settles, Greptile has 10 minutes to return a score for the head commit. This limit includes requests and retries. A timeout fails the watch. The task’s `--timeout` limits the overall wait. Read the line with `homebased task log <id> --tail 5` and resume from `plan.json`. Do not use T3's `watch_pull_request`, which wakes the thread for every bot comment, or poll in the turn.

## merge

Merge only after the greptile step passed, when it is in the plan, and required CI is green: `gh pr merge <n> --squash --match-head-commit <sha>`. Leave out `--delete-branch`, which fails in a worktree; clean deletes the branches. Then run `git pull --ff-only` in the main checkout, the first entry of `git worktree list`, and stop when it is not on the default branch or the pull fails.
