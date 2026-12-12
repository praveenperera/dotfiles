# PR stacks

[ship](../../ship/SKILL.md) covers per-PR steps (watch-pr, Greptile, Sol, merge, deploy).

## READY bar

- Define the bar in one file before starting agents (reuse the repo's bar file if it has one; never copy it into the state file) and link it from the state file and every brief. A PR is READY only when all items pass; track progress as items met / planned.
- Typical items:
  - **Stacked:** base is the PR below, and lower head is an ancestor (`git merge-base --is-ancestor`)
  - **Complete:** PR body done; no unresolved review threads
  - **Reviewed:** complete the [selected review rounds](../../use-agents/SKILL.md#default-routing). Record any fixes made after the last round. Review later code changes outside those rounds separately.
  - **CI:** passes on current head SHA

## Ownership

- One agent owns one stack or layer; two agents never write to the same branch.
- Before launching parallel branches, compare core files they touch. On overlap, serialize them or assign the refactor to one branch and list those files under the other's "Not yours"; log the overlap and choice in the state file.
- The root owns rebases and merge order: route fixes to the lowest PR they belong in, then have upper PRs rebased.
- Only the user merges unless they say otherwise; record merge order and command in the state file.
