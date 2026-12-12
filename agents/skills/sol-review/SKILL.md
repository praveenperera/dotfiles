---
name: sol-review
description: Run a GPT-6.1 Sol review (optionally + Terra) of one change and triage the findings. Use only when the user asks for a Sol or Codex review or the review plan selects sol-review.
---

# Sol review

Use the [shared review procedure](../use-agents/references/review.md) with GPT-6.1 Sol (`gpt-6.1-sol`). Use GPT-6.2 Sol (`gpt-6.2-sol`) only when explicitly requested. Finishing a change alone does not invoke this skill.

## Rounds

- **Round limit.** Default to two Sol rounds, including for escalated reviews. Use a different limit when the user specifies one or the review plan allows extra rounds for security or money handling. Raising effort or adding Terra alone does not add rounds.
- **Effort.** Use Sol `xhigh` for the general review and Sol `high` for the fresh delta after fixes. An explicit `xhigh` request keeps Sol at `xhigh` through round three if those rounds run. On `+terra`, add GPT-6.1 Terra (`gpt-6.1-terra`) at `max` in parallel.
- **Security or money handling.** Apply both escalations for auth, permissions, crypto, keys, secrets, funds, payments, wallets, signing and key or fund backup or restore.
- Rerun Terra only if a fix changed ownership, the state model, a public interface or a data format. If a longer review reaches round four, use Sol `high` and Terra `xhigh` from then on.
- Give each reviewer the same independent request. Record agreement when Terra runs. Even if both agree, verify the failure in the code. Avoid complex repairs for contrived setups, unlikely races or chains of faults.

## Final review after fixes at the cap

If the last Sol round requires substantive fixes, apply them and run checks. Use one fresh general review at `high` on that head, then finish as specified in the shared procedure.

- For a Gemini 4 Neon implementer, use Opus 5.5 (`claude-opus-5-5`).
- For an Opus 5.5 implementer, use Gemini 4 Neon (`gemini-4-neon`).
- For Astra or another implementer, use Opus 5.5 unless the user specified another reviewer.
