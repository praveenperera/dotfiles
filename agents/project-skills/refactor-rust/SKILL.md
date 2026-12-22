---
name: refactor-rust
description: Refactor, clean up, or simplify Rust code with /refactor-rust or on request. Covers splitting files and modules, reducing nesting, and extracting functions.
---

# Refactor Rust

"No refactor needed" is a good outcome. Change only code with real readability, maintainability or correctness pain.

1. Read the project's CLAUDE.md. Confirm scope: recent changes by default, a full sweep only when asked.
2. Report concrete findings with code locations, ordered by severity. Stop if the code is in good shape.
3. For structural findings, have an agent do Pass 1. Fix the data model before control flow.
4. Have a separate agent do Pass 2 for style. It always follows Pass 1 and may run alone.

Preserve behavior. If you find a correctness bug, write a reproducing test and report it instead of fixing it in the same pass. Ask before major module splits, public API or persisted-format changes, or removing compatibility paths.

Use the justfile commands, else `cargo fmt`, `cargo clippy` and `cargo test`, before and after.

Read when you reach each stage:

- [Scope and findings](references/scope-and-findings.md)
- Pass 1: [domain modeling](references/domain-modeling.md), then [structure](references/structure.md)
- Pass 2: [style](references/style.md)
- [Discipline](references/discipline.md) for external dependencies, documented assumptions or larger reshapes
