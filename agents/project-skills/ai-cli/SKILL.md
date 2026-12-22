---
name: ai-cli
description: Design or review LLM-friendly CLIs for AI agents.
---

# CLIs for AI agents

Treat every flag, output field and exit code as an API contract. At minimum:

- Use noun-verb commands with self-documenting `--help`.
- Offer `--json` on every command that returns data. Send data to stdout and everything else to stderr.
- Return stable, distinct exit codes. Never exit 0 on error.
- Never prompt, page or print color when input or output is piped. Offer `--yes`/`--no-prompt`, `--dry-run` and `--quiet`.
- Make operations idempotent, and return structured errors that say whether to retry.

When designing or reviewing a CLI, check it against [all 15 rules and the anti-patterns](references/rules.md). Read [evidence and sources](references/evidence.md) only to justify a choice or compare with `gh`.
