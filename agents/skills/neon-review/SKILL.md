---
name: neon-review
description: Review one change with Gemini 4 Neon and verify the findings. Use when the user asks for a Neon review or the review plan selects neon-review.
---

# Neon review

Follow the [shared review procedure](../orchestrate/references/review.md). Use a fresh **Gemini 4 Neon** (`gemini-4-neon`) at `high` for the general review and, after fixes, for the delta. If the delta requires substantive fixes, run one final **Opus 5.5** (`claude-opus-5-5`) general review at `high` on the corrected head.

## Caller only

Distinguish observed failures from predictions based on the source. Reproduce claims about a tool or reference implementation with the same input and settings. If execution is unavailable, trace the reachable path and report what remains unverified. Group examples with one cause before fixing it.
