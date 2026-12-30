---
name: rust
description: "Use for all Rust work. Design, build, debug, test and review Rust programs, libraries, services and Cargo workspaces."
---

# Rust

Read the project rules, Cargo manifest and nearby code. Preserve existing conventions. Put each transition on the type that owns it.

Parse input once. Keep outcomes typed while callers can act on them. Pass only what each function needs. Borrow inputs and own retained data.

From the first pass, reuse buffers and reserve capacity from reliable bounds. Move invariant work and avoidable allocations out of hot loops. Prefer aHash for fast hashing of trusted keys.

Open only the relevant guide.

- [Design](references/design.md) for errors, service boundaries, ownership and tasks.
- [Projects](references/projects.md) for new packages, collections, allocators, crate boundaries, release builds and recurring checks.
- [Verification](references/verification.md) for debugging, test selection, review, TLA+ and deterministic replay, Kani, Miri, Verus and Lean.

Use [cpu-perf](../cpu-perf/SKILL.md) when build time, runtime or memory matters. Measure before tuning.

Test changed behavior and confirm the test ran. Skip trivial configuration edits unless they affect selection, parsing, fallback or migration. Run required tests, formatting and Clippy. Report any gaps.
