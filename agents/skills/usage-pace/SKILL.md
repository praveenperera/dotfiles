---
name: usage-pace
description: Check Codex, Claude or Gemini usage and pace, or wake this agent when a condition is met.
---

# Usage and pace

Run `cmd usage accounts --json`. Filter by `--provider codex` or `--account <id>`, using the exact account ID.

- Only live windows have pace, in percentage points. Positive means ahead of pace and negative means behind.
- Weekly provider totals use plan weights and individual reset times. Check `errors` and missing totals.
- Convert Unix seconds to US Central time with AM or PM.

Read [alerts](references/alerts.md) to wake this thread when a condition is met. Choose one alert, save its ID and end the turn. Read [callbacks](references/callbacks.md) to run an executable instead.
