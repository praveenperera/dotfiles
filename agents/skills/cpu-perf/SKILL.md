---
name: cpu-perf
description: "Write efficient Rust, tune Cargo builds, and profile CPU performance on Linux and macOS. Use for latency, throughput, memory, SIMD, scaling, regressions and I/O stalls."
---

# CPU performance

For CPU tuning, follow the [measurement workflow](references/workflow.md). Fix an input and check outputs. Measure the full workload before profiling. Use paired runs to verify gains against noise. Report the baseline, result, uncertainty and remaining bottleneck.

For new Rust code, borrow inputs, reserve predictable capacity and follow the project's allocator policy. Open only the guide you need.

- [Allocators](references/rust-allocators.md) for mimalloc, per-collection allocation and object lifetimes.
- [Data layout](references/rust-layout.md) for copies, strings, hashing and buffer reuse.
- [Compute](references/rust-compute.md) for vectorization, parallelism and contention.
- [Builds](references/rust-builds.md) for Cargo workspaces, crate boundaries, slow edits, profiles and linking.
- [Experiments](references/rust-experiments.md) for measured tradeoffs and failure cases.

Require a measured end-to-end gain before adding custom allocators, unsafe code or handwritten SIMD. Preserve arithmetic, ownership and security guarantees.
