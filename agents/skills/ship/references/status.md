# Status mode

When the plan's mode is `status`, change nothing and ask nothing. Report what is unfinished:

- unticked items in this task's `_scratch/*/TASKS.md`
- uncommitted changes in this task's files and unpushed commits
- the PR's state, Greptile score, unresolved threads, and CI
- whether the pushed commit was deployed, marking it unverified when nothing in this session shows it

End with the exact `/ship` command that would finish the work, or say that nothing is left.
