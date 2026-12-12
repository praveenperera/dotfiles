# Choose agents

Use this reference directly for a single task or review. Start the full [orchestration workflow](../SKILL.md) only when it applies.

## Provider limits

Only an explicit restriction limits every role and round to one provider. “Use Opus” selects Opus for the requested role and still permits Sol review.

- **Claude only** — Opus implements. A fresh Opus at `high` reviews.
- **OpenAI only** — Astra implements. Sol reviews.

Honor the user's model and effort choices until changed. Explain any departure from a preference. Skip optional rounds outside the allowed providers. Report unavailable models, effort levels or conflicting requirements without substitution.

## Default routing

Astra (`gpt-6.3-astra`) at `high` implements and fixes orchestrated changes. Otherwise default to Opus (`claude-opus-5-5`) at `medium`, or `high` for edge cases. The user can also select Neon (`gemini-4-neon`) to implement.

For orchestrated PRs, larger changes and requested reviews, choose by implementer. Follow the linked skill for subsequent rounds.

| Implementer | First review |
| --- | --- |
| Astra | [Opus](../../opus-review/SKILL.md) at `high`, or [Neon](../../neon-review/SKILL.md) at `high` if requested |
| Opus, Neon, other or unknown | [Sol](../../sol-review/SKILL.md) at `xhigh` |

A named reviewer overrides the default. Keep required repository reviews. For security or money handling, use [one paired review](review.md#security-or-money-handling).

## Launch

Use the [runner guide](../../homebased/references/t3.md#choosing-the-runner) in T3. Outside T3, default to a [worker](../../homebased/references/worker.md). For CLI runs, use the [run directory and brief](delegate-run.md) with [Claude](claude-cli.md) or [Codex](codex-cli.md). For reviews, give each reviewer only the [independent request](review.md#reviewer-request).
