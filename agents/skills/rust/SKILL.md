---
name: rust
description: "Use for all Rust work. Design, build, debug, test and review Rust programs, libraries, services and Cargo workspaces."
---

# Rust

Read the project rules, Cargo manifest and nearby code. Preserve existing conventions. Identify the owner of each state transition and the result the caller needs.

Parse input once. Keep outcomes typed while a caller can act on them. Pass values or narrow capabilities into core logic. Borrow inputs and own retained data.

- [Design](references/design.md) for errors, service boundaries, ownership and tasks.
- [Projects](references/projects.md) for new packages, crate boundaries, build settings and recurring checks.
- [Verification](references/verification.md) for Kani on bounded decisions, Miri on unsafe host memory and Verus on invariants over supported Rust.

Use [cpu-perf](../cpu-perf/SKILL.md) when build time, runtime or memory matters. Measure before tuning.

After edits, run a focused test and confirm it ran. Finish with the project's required tests, formatting and Clippy checks. Report any gaps.
