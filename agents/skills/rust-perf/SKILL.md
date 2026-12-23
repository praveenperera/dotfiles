---
name: rust-perf
description: "Write efficient Rust and tune allocation, collections, CPU loops, concurrency and Cargo build times."
---

# Rust performance

For new code, borrow inputs, reserve predictable capacity and use the project's allocator policy. Open only the relevant guide.

- [Allocators](references/allocators.md) for mimalloc setup, Rust 1.100 and different object lifetimes.
- [Data layout](references/layout.md) for copies, strings, hashing and buffer reuse.
- [Compute](references/compute.md) for vectorization, parallelism and contention.
- [Builds](references/builds.md) for slow edits, profiles and linking.
- [Experiments](references/experiments.md) for measured tradeoffs and failure cases.

For CPU tuning, follow [cpu-perf](../cpu-perf/SKILL.md). Profile a representative workload and verify outputs. Require a measured end-to-end gain before adding custom allocators, unsafe code or handwritten SIMD. Preserve arithmetic, ownership and security guarantees.
