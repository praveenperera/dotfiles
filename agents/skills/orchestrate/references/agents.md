# Choose agents

## Provider limits

Only an explicit restriction limits every role and round to one provider. “Use Opus” selects Opus for the requested role and still permits Sol review.

- **Claude only** — Opus implements at `high`. A fresh Opus at `high` reviews.
- **OpenAI only** — Astra implements at `medium`. Sol reviews at `xhigh`.

Honor the user's model and effort choices until changed. Explain any departure from a preference. Skip optional rounds outside the allowed providers. Report unavailable models, effort levels or conflicting requirements without substitution.

## Default routing

Choose by risk and scope. Use the same implementer for fixes unless the [handoff rule](#second-substantive-correction) applies.

| Work | Implementer | First review |
| --- | --- | --- |
| Small changes with a known fix and exact checks, such as test expectations, CI configuration or docs | Astra 6.3 `medium` | [Opus 5.5](../../opus-review/SKILL.md) `high` |
| Complex changes, unclear causes or correctness risks such as concurrency, ownership, code generation or replay | Opus 5.5 `high` | [Sol 6.1](../../sol-review/SKILL.md) `xhigh` |

For major correctness changes, consider an additional independent Astra `high` review. Reserve Astra `high` implementation for large mechanical refactors with strict preservation checks. For security or money handling, use [one paired review](review.md#security-or-money-handling).

For orchestrated PRs, larger changes and requested reviews, route by actual implementer. Opus reviews either Astra effort. Use [Neon](../../neon-review/SKILL.md) at `high` when requested. Sol reviews Opus, Neon and other or unknown work. Honor named reviewers and required repository reviews.

## Second substantive correction

For Astra `medium`, record each substantive correction round in the progress file. Count changes to behavior or the checks that prove it. Multiple findings in one round count once. Ignore cosmetic changes. Hand off before the second such round unless an explicit provider or model choice prevents it.

Astra records the current revision, verified failures and checks, then reports blocked for handoff. The root transfers the same work to a fresh Opus `high` child. After fixes and checks, run one fresh Sol `xhigh` general review in place of the usual final review. Keep the existing round limit.

## Launch

Use [child threads](briefs.md) for implementation, PRs, phases and long work. Reserve [T3 subagents](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/t3.md#choosing-the-runner) (`delegate_task`) for short read-only tasks, including [independent reviews](review.md#reviewer-request). Never nest them.
