---
name: rust
description: "Use for all Rust work. Design, build, debug, test and review Rust programs, libraries, services and Cargo workspaces."
---

# Rust

Read the project rules, Cargo manifest and nearby code. Preserve existing conventions. Put each transition on the type that owns it.

Parse input once. Keep outcomes typed while a caller can act on them. Pass only what a function needs, such as a timestamp for an expiry check. Borrow inputs and own retained data.

Open only the guide you need.

- [Design](references/design.md) for errors, service boundaries, ownership and tasks.
- [Projects](references/projects.md) for new packages, crate boundaries, build settings and recurring checks.
- [Verification](references/verification.md) for debugging, tests, review, Kani, Miri and Verus.

Use [cpu-perf](../cpu-perf/SKILL.md) when build time, runtime or memory matters. Measure before tuning.

Test changed behavior and confirm the test ran. Skip trivial configuration edits unless they affect selection, parsing, fallback or migration. Finish with the project's required tests, formatting and Clippy checks. Report any gaps.
