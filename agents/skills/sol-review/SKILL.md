---
name: sol-review
description: Run a GPT-6.1 Sol review of one change and triage the findings. Use only when the user asks for a Sol or Codex review or the review plan selects sol-review.
---

# Sol review

Use the [shared review procedure](../orchestrate/references/review.md) with GPT-6.1 Sol (`gpt-6.1-sol`). Use GPT-6.2 Sol (`gpt-6.2-sol`) only when explicitly requested. Finishing a change alone does not invoke this skill.

## Rounds

For direct security or money-handling changes, run [one paired cross-model review](../orchestrate/references/review.md#security-or-money-handling) with Sol at `xhigh` and a second eligible cross-model reviewer (or Sol `xhigh` alone when provider limits allow only OpenAI; never Astra unless explicitly asked) in place of the sequence below.

For standalone reviews outside T3, launch the [Codex CLI](../../references/codex-cli.md) through homebased. Keep the same review procedure and report any unavailable round.

- **Round limit.** Default to two Sol rounds and at most one final review. An explicit Sol count replaces the two-round default and leaves room for one final review unless the user limits the total or requires Sol only. For example, four Sol rounds allow up to five reviews. Four total rounds allow three Sol rounds and one final review. A lower total limit truncates the sequence.
- **Order and effort.** Start with a full Sol review at `xhigh`. After fixes and checks, use a fresh Sol delta at `high` for each remaining Sol round. An explicit Sol effort applies to all Sol rounds unless the user specifies otherwise. Stop when there is nothing to fix.

## Final review after fixes at the cap

Only after substantive fixes to the last Sol round and passing checks, use one fresh general review at `high` if a round remains and the reviewer is permitted. With OpenAI only, skip this default cross-model review. Stop after triage, fixes and checks.

- For a Gemini 4 Neon implementer, use Opus 5.5 (`claude-opus-5-5`).
- For an Opus 5.5 implementer, use Gemini 4 Neon (`gemini-4-neon`).
- For Astra or another implementer, use Opus 5.5 unless the user specified another reviewer.
