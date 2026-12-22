---
name: sol-review
description: Run a GPT-6.1 Sol review of one change and triage the findings. Use only when the user asks for a Sol or Codex review or the review plan selects sol-review.
---

# Sol review

Use the [shared review procedure](../orchestrate/references/review.md) with GPT-6.1 Sol (`gpt-6.1-sol`). Use GPT-6.2 Sol (`gpt-6.2-sol`) only when explicitly requested. Finishing a change alone does not invoke this skill.

For standalone reviews outside T3, launch the [Codex CLI](../../references/codex-cli.md) through homebased. Report any unavailable round.

## Rounds

1. Start with a full review at `xhigh`. After fixes and checks, use a fresh delta at `high` for each remaining round. An explicit Sol effort applies to every Sol round. Stop when there is nothing to fix.
2. Default to two Sol rounds and at most one final review by another model. Read [round limits](references/round-limits.md) when the user sets a count, or after substantive fixes to the last Sol round.

For direct security or money-handling changes, run [one paired cross-model review](../orchestrate/references/review.md#security-or-money-handling) instead, with Sol at `xhigh` and a second eligible reviewer (Sol alone when provider limits allow only OpenAI, never Astra unless explicitly asked).
