---
name: refactor-typescript
description: Refactor, clean up, or simplify TypeScript (TS) code with /refactor-typescript or on request. Covers splitting files and modules, reducing nesting, and improving domain models.
---

# Refactor TypeScript

"No refactor needed" is a good outcome. Change only code with real readability, maintainability or correctness pain.

1. Read AGENTS.md, CLAUDE.md, package.json and the tsconfig, lint and formatter config. Confirm scope: recent changes by default, a full sweep only when asked.
2. Report concrete findings with code locations, ordered by severity. Stop if the code is in good shape.
3. For structural findings, have an agent do Pass 1. Fix the data model before control flow.
4. Have a separate agent do Pass 2 for style. It always follows Pass 1 and may run alone.

Preserve behavior. If you find a correctness bug, write a reproducing test and report it instead of fixing it in the same pass. Ask before major module splits, public API, persisted data or route changes, removing compatibility paths, or broad component rewrites.

Run the project's own format, lint, typecheck and relevant test commands. Run tests before and after when behavior is at risk.

Read when you reach each stage:

- [Scope and findings](references/scope-and-findings.md)
- Pass 1: [domain modeling](references/domain-modeling.md), then [structure](references/structure.md)
- Pass 2: [style](references/style.md)
- [Discipline](references/discipline.md) for external dependencies, documented assumptions or larger reshapes
