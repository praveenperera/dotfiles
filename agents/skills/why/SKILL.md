---
name: why
description: On $why or /why, investigate design rationale, regressions, and postmortems using evidence of past decisions about code, architecture, thresholds, or products.
disable-model-invocation: true
---

# Why

Recover rationale from evidence. Do not turn the current code shape into a story about its intent.

1. Anchor the question to exact files, symbols, commits and pull requests. If the target is vague, state your best reading and proceed.
2. Start with source control, then search the records that can change the answer. Read [sources](references/sources.md) when a commit or pull request does not already state the reason.
3. Classify each claim as **direct** (a source states it), **supported** (facts point to it), **inferred** (hedge it) or **unknown** (say what you searched). Use "because" only for direct or supported claims. Read [evidence](references/evidence.md) before writing up a result or briefing investigators.
4. Answer first, then give citations, inferences, competing explanations and gaps. If the user plans a change, say what to preserve, what is safe to change and the main risk.

This is a read-only skill. Do not change code or external records unless separately asked. Keep private conversation details out of public artifacts.
