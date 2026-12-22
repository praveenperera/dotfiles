# Sol review step

Reuse a prior review only if it satisfies the plan's Sol requirement and returned a clean verdict in this run on the same base and head with no changes since. An Opus or Neon review alone cannot satisfy a required Sol step. Cite the model, effort, head SHA and report location. When the user asks for a fresh review, run one anyway.

Otherwise, review the change against the merge base of the default branch, including uncommitted work, with GPT-6.1 Sol at the plan's effort in a fresh read-only session. Use the [independent request](../../orchestrate/references/review.md#reviewer-request) and the plan's `sol via:` transport. Run `delegate_task` with model `gpt-6.1-sol`, or use `codex exec` from [codex-cli.md](../../../references/codex-cli.md) through [homebased](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/SKILL.md) when it will run long.

Fix the actionable findings, which are correctness, security, data-loss, and maintainability problems; drop style preferences and speculation. Run the repository's checks, then run a delta review of the fixes and the behavior they touch, not a second full review. Run a broader review only when the fixes changed the design. When the delta review still has actionable findings, stop and report them.
