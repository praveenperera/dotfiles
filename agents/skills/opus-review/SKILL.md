---
name: opus-review
description: Review one change with Claude Opus 5.6 and verify the findings. Use when requested or selected by the review plan.
---

# Opus review

Use **Opus 5.6** (`claude-opus-5-6`) at `high`. For direct security or money-handling changes, run [one paired cross-model review](../orchestrate/references/review.md#security-or-money-handling) (never Astra unless explicitly asked). Otherwise follow the [shared review order](../orchestrate/references/review.md#review-order). After substantive fixes, the default next reviewer is **Gemini 4 Neon** at `high`.

## Caller only

For standalone reviews outside T3, launch the [Claude CLI](../../references/claude-cli.md) through homebased. Keep the same review procedure and report any unavailable round.

Check the reported failure, explanation and proposed fix separately. A failing operation can be real even when the suggested cause is wrong. Try the proposed regression test on the reviewed version first. Preserve existing guarantees when choosing the repair.
