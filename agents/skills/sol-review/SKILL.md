---
name: sol-review
description: Run a GPT-6.1 Sol review of one change and triage the findings. Use only when the user asks for a Sol or Codex review or the review plan selects sol-review.
---

# Sol review

Use the [shared review procedure](../orchestrate/references/review.md) with GPT-6.1 Sol (`gpt-6.1-sol`). Use GPT-6.2 Sol (`gpt-6.2-sol`) only when explicitly requested. Finishing a change alone does not invoke this skill.

## Rounds

For standalone reviews outside T3, launch the [Codex CLI](../../references/codex-cli.md) through homebased. Keep the same review procedure and report any unavailable round.

- **Round limit.** Default to two Sol rounds unless the user specifies another limit. For [security or money handling](../orchestrate/references/review.md#security-or-money-handling), follow the paired review procedure instead of this loop.
- **Effort.** Use Sol `xhigh` for the general review and Sol `high` for the fresh delta after fixes. An explicit `xhigh` request keeps Sol at `xhigh` through round three if those rounds run.

## Final review after fixes at the cap

If the last Sol round requires substantive fixes, apply them and run checks. Use one fresh general review at `high` on that head, then finish as specified in the shared procedure.

- For a Gemini 4 Neon implementer, use Opus 5.5 (`claude-opus-5-5`).
- For an Opus 5.5 implementer, use Gemini 4 Neon (`gemini-4-neon`).
- For Astra or another implementer, use Opus 5.5 unless the user specified another reviewer.
