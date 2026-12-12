---
name: use-agents
description: Choose models, effort and runners when the user requests agents, specifies a model mix or invokes $use-agents.
disable-model-invocation: true
---

# Use agents

**Limit work to one provider only when the user explicitly asks.** “Use Opus” selects Opus for the requested role. It still allows a Sol review. “Claude only” applies to every role and round.

- **Claude only** — Opus implements. A fresh Opus at `high` reviews.
- **OpenAI only** — Astra implements. Sol reviews.

Skip optional rounds outside the requested provider. Report missing or conflicting required reviews. Honor explicit model and effort choices until the user changes them. Depart from a preference only for a specific task need and say why. Report unavailable models or effort levels without substitution.

## Default routing

Under [orchestrate](../orchestrate/SKILL.md), use Astra at `high` for implementation and fixes. Default to Opus for other delegated work. Choose reviewers by who wrote the change, independent of the root model.

| Model | Use | Effort |
| --- | --- | --- |
| Astra (`gpt-6.3-astra`) | Orchestrated implementation, second opinions and paired reviews | `high` for implementation and paired reviews |
| Opus (`claude-opus-5-5`) | General work and [review of Astra changes](../opus-review/SKILL.md) | `medium` by default, `high` for reviews or edge cases, `xhigh` only on request |
| Neon (`gemini-4-neon`) | [Review of Astra changes](../neon-review/SKILL.md) on request, or implementation when selected | `high` for reviews |
| Sol (`gpt-6.1-sol`) | [Review of all other changes](../sol-review/SKILL.md), including Opus and Neon work | `xhigh` then `high` |

Never use Anthropic `max`. Use [Grok 4.5](../ask-grok/SKILL.md) at `high` only to read X posts. Use Fable, Luna or other Sol versions only on request. The same applies to Sol implementation and exploration.

For orchestrated PRs, larger changes and requested reviews, follow the [independent review procedure](references/review.md) and the linked reviewer skill for each round.

Keep required repository reviews. A named reviewer overrides the default but cannot meet a requirement for another model.

## Security or money handling

For authentication, permissions, cryptography, secrets, keys, signing, funds, payments, wallets or backup or recovery of keys or funds, replace the usual rounds with **one parallel review**. Pair the primary reviewer with a fresh Astra at `high`. Give both the same [independent request](references/review.md#reviewer-request). Verify findings, fix confirmed defects and rerun checks.

## Choose the runner

- **In T3** use a T3 subagent (`delegate_task`) for short tasks without long waits. Use a [child thread](../homebased/references/t3.md) for phases, experiments or work over an hour.
- **Under orchestrate** follow the [child thread rules](../orchestrate/references/briefs.md). T3 subagents do quick read-only work only. Never nest them.
- **Outside T3** default to a [homebased worker](../homebased/references/worker.md). Reserve in-session subagents for narrow, independent tasks that finish this turn.

The root owns design, integration and acceptance. Give each implementer a [self-contained brief](references/delegate-run.md) with separate ownership. Check the diffs and report results, evidence and gaps together.

## Long work

Submit long commands, CI checks and memory-heavy work through [homebased](../homebased/SKILL.md). Queue all GPU work. Wait only on your own submissions.

- [Child threads](../homebased/references/t3.md) use `homebased wait --long` for work over an hour and finish with `homebased thread report`.
- Codex and Antigravity T3 subagents must finish in one turn. For short Claude waits, follow the [T3 instructions](../homebased/references/t3.md).
- [Workers](../homebased/references/worker.md) report `waiting --on` with continuation notes and exit.

## Launch references

[Claude CLI](references/claude-cli.md) · [Codex CLI](references/codex-cli.md) · [Native Codex](references/codex-native.md) · [T3 and Neon](references/review.md#reviewer-request)
