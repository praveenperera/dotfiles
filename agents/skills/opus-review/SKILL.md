---
name: opus-review
description: Review one change with Claude Opus 5.5 and verify the findings. Use when the user asks for an Opus review or the review plan selects opus-review. Default for Astra work under orchestrate.
---

# Opus review

Follow the [shared review procedure](../orchestrate/references/review.md). Use a fresh **Opus 5.5** (`claude-opus-5-5`) at `high` for the general review and, after fixes, for the delta. After substantive delta fixes, unless the [Astra handoff rule](../orchestrate/references/agents.md#second-substantive-correction) applies, run one final **Gemini 4 Neon** (`gemini-4-neon`) general review at `high` on the corrected head.

## Caller only

For standalone reviews outside T3, launch the [Claude CLI](../../references/claude-cli.md) through homebased. Keep the same review procedure and report any unavailable round.

Check the reported failure, explanation and proposed fix separately. A failing operation can be real even when the suggested cause is wrong. Try the proposed regression test on the reviewed version first. Preserve existing guarantees when choosing the repair.
