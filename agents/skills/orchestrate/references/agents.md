# Choose agents

## Provider limits

Only an explicit restriction limits every role and round to one provider. “Use Opus” selects Opus for the requested role and still permits Sol review.

- **Claude only** — Opus implements at `high`. A fresh Opus at `high` reviews.
- **OpenAI only** — Astra implements at `medium`. Sol reviews at `xhigh`.

Honor the user's model and effort choices until changed. Explain any departure from a preference. Skip optional rounds outside the allowed providers. Report unavailable models, effort levels or conflicting requirements without substitution.

## Default routing

Start implementation and fixes with **Astra 6.3 at `medium`**, including complex work. Check [results for this domain](results.md) before assigning work. Honor explicit choices.

Choose the first independent review by actual implementer. Keep required repository reviews and named overrides.

- **Astra at either effort** — [Opus 5.5](../../opus-review/SKILL.md) at `high`, or [Neon](../../neon-review/SKILL.md) at `high` when requested.
- **Opus, Neon or other implementers** — [Sol 6.1](../../sol-review/SKILL.md) at `xhigh`.

For major correctness changes, consider an additional independent Astra `high` review. For security or money handling, use [one paired review](review.md#security-or-money-handling).

## When progress stalls

The root decides whether to continue, try Astra `high` or switch to Opus `high`. Use the failure, evidence of progress and results on similar tasks. Repeated regressions or a disproved approach can justify a change. No correction count forces a switch. Fix missing inputs or infrastructure problems directly.

Record the reason and the [outcome of the attempt](results.md). For a change, transfer ownership once using the [replacement procedure](ops.md#replacing-an-agent). Carry forward the revision, verified failures, checks and remaining review rounds. Choose the next reviewer by the new implementer. A change never resets the review limit.

## Launch

Use [child threads](briefs.md) for implementation, PRs, phases and long work. Reserve [T3 subagents](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/t3.md#choosing-the-runner) (`delegate_task`) for short read-only tasks, including [independent reviews](review.md#reviewer-request). Never nest them.
