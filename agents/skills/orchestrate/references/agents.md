# Choose agents

## Provider limits

Only an explicit restriction limits every role and round to one provider. “Use Opus” selects Opus for the requested role and still permits Sol review.

- **Claude only** — Opus implements at `high`. A fresh Opus at `high` reviews.
- **OpenAI only** — Astra implements at `medium`. Sol reviews at `xhigh`.

Apply explicit restrictions before choosing a default reviewer. If a restriction excludes the default, select the first permitted model from Neon, Opus and Sol that differs from the implementer. For example, with Astra and no Gemini, start with Opus. Keep the single-provider routes above. Honor named reviewers, required pairs and effort choices. If a requirement conflicts or a selected model is unavailable, report it and stop without substitution.

## Default routing

Default to **Astra 6.3 at `medium`** for implementation and fixes. Honor explicit choices.

Choose **Astra `low`** for a mechanical task when the brief can state the expected result and how to verify it in full. Examples include checking archives against a manifest, summarizing verified runs or moving code with checks for unchanged behavior and test coverage.

Keep `medium` when the child must decide what behavior is correct, assess public claims or change shared state, evaluation order or compatibility. If a `low` task uncovers one of these decisions, reassess the effort before continuing.

Choose the first independent review by actual implementer. Keep required repository reviews and named overrides.

- **Astra at any effort** — [Neon](../../neon-review/SKILL.md) at `high` first. If the user requests [Opus 5.6](../../opus-review/SKILL.md) first, start with Opus at `high`.
- **Opus, Neon or other implementers** — [Sol 6.1](../../sol-review/SKILL.md) at `xhigh`.

Use the [review order and limits](review.md#review-order) for the selected skill. For direct security or money-handling changes, use [one paired cross-model review](review.md#security-or-money-handling) (do not use Astra for code reviews unless explicitly asked).

## When progress stalls

The root decides whether to continue, try Astra `high` or switch to Opus `high`. Use the current failure and evidence of progress. Do not wait for the one-hour check to address a blocker. Repeated regressions or a disproved approach can justify a change. No correction count forces a switch. Fix missing inputs or infrastructure problems directly.

Record the reason in the state file. Transfer ownership once using the [replacement procedure](ops.md#replacing-an-agent). Carry forward the revision, verified failures, checks, next reviewer and remaining rounds. Keep the review order when only the session or effort changes. If the implementation model changes, select its first reviewer for the next available round. Never reset the total limit.

## Launch

Use [child threads](briefs.md) for implementation, PRs, phases and long work. Reserve [T3 subagents](https://github.com/avencera/homebased/blob/master/.agents/skills/homebased/references/t3.md#choosing-the-runner) (`delegate_task`) for short read-only tasks, including [independent reviews](review.md#reviewer-request). Never nest them.
