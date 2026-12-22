---
name: correct
description: Find and prevent repeated agent mistakes in a repo or workflow. Use on $correct, /correct, or requests to investigate recurring loops. Prefer design, types, checks, and tests to prose rules.
disable-model-invocation: true
---

# Correct

Find the mistakes agents keep repeating and prevent them at the highest level that works. Do not turn one-off issues into permanent rules.

Assume every future contributor is an agent that sees only the files it opened, copies the nearest example, and takes the shortest path that compiles.

1. Read [evidence](references/evidence.md) and group mistakes into classes. A class counts after two occurrences, or one when it broke an existing rule. Fix a shared cause once.
2. Prefer, in order: architecture with one owner and one supported way, then types, lints or checks, then behavior tests. Use instructions only for judgment calls code cannot enforce.
3. Read [fixing](references/fixing.md) before editing. Prove each new check fails against a real past mistake, then run the repository's checks. Commit only when asked. Propose global skill or instruction edits first unless already authorized.
4. Report what was kept or fixed with evidence, what was dropped, and what needs approval.
