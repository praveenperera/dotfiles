---
name: neon-review
description: Review one change with Gemini 4 Neon and verify the findings. Use when requested or selected by the review plan. Default for Astra work under orchestrate.
---

# Neon review

Use **Gemini 4 Neon** (`gemini-4-neon`) at `high`. For direct security or money-handling changes, run [one paired cross-model review](../orchestrate/references/review.md#security-or-money-handling) (never Astra unless explicitly asked). Otherwise follow the [shared review order](../orchestrate/references/review.md#review-order). After substantive fixes, the default next reviewer is **Opus 5.5** at `high`.

## Caller only

Distinguish observed failures from predictions based on the source. Reproduce claims about a tool or reference implementation with the same input and settings. If execution is unavailable, trace the reachable path and report what remains unverified. Group examples with one cause before fixing it.
