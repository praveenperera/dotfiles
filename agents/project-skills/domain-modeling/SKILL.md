---
name: domain-modeling
description: Build or refine a project's domain model when discussing terminology, writing CONTEXT.md, or recording or editing an ADR.
---

# Domain modeling

Use this to change the domain model, not just to read its vocabulary.

- Challenge terms that conflict with `CONTEXT.md`, and propose one precise name for vague ones.
- Test relationships with concrete edge cases, and check claims against the code. Surface contradictions.
- Update `CONTEXT.md` as soon as a term is settled. It is a glossary only: no implementation details, specs or scratch notes.
- Offer an ADR only when the decision is hard to reverse, surprising without context, and a real trade-off.
- Create files only when there is something to write.

Read by task:

- [Session practice](references/session-practice.md) for example challenges and the full ADR test
- [File layout](references/file-layout.md) for single- and multi-context repos (`CONTEXT-MAP.md`)
- [CONTEXT.md format](CONTEXT-FORMAT.md)
- [ADR format](ADR-FORMAT.md)
