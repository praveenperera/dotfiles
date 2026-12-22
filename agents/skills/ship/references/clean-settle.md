# Clean and settle steps

## Track what this run creates

Append one line per created item to `_scratch/ship/<task>/created.txt` as `<kind> <value>`, in the same command that creates the item, such as `git switch -c <branch> && echo "branch <branch>" >> _scratch/ship/<task>/created.txt`, not as a separate call. Kinds: `worktree`, `branch`, `remote-branch`, `scratch`, `tmp`, `process`, `monitor`, `homebased-task`, `container`, `image`, `preview`. The clean step deletes only what this manifest lists. Add items this task created before `/ship` was invoked, such as its worktree, branch, and `_scratch/<task>/`, when the conversation shows that this task created them; append those in the first command of the run.

## clean

Remove each manifest item that is still present, then the manifest:

- **Worktree and branch:** remove a worktree with `git worktree remove` only when it has no uncommitted or untracked changes, and leave one you are standing in by changing to the main checkout first. Delete a branch with `git branch -d`, which succeeds only when its commits are on the default branch. After a squash merge, the branch counts as merged only when `gh pr view <n> --json state,headRefOid` shows `MERGED` and `headRefOid` equals the local branch tip; then `git branch -D` is allowed, and `git push origin --delete <branch>` removes the remote branch. Never use `--force` or `-D` in any other case. While the PR is open, keep both.
- **Scratch:** before deleting `_scratch/<task>/` and `_scratch/ship/<task>/`, move anything the final report links to into `~/code/private-workbench/ops/<repo>/ship/<task>/`.
- **Processes and services:** stop dev servers, background shells, and homebased tasks/services this run started that are still running, and close the previews it opened.
- **Containers and images:** remove the ones built only for testing.

Never touch stashes, other agents' worktrees or scratch, or anything not in the manifest. List anything you kept, with the reason.

## settle

Opt-in: no repository includes it by default, so it runs only when the user asks for it, with `+settle` (or `+s` or `+set`) or a clear request such as "and settle this thread". The resolver drops it outside a T3 thread and prints `skipped: settle`; report that. Otherwise, only when every earlier step succeeded and nothing needs the user, call `t3_thread_organize` with `action: "settle"` and no `threadId` as the last tool call of the turn. T3 applies it when the turn ends.
