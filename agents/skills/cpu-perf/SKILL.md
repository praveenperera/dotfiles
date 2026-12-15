---
name: cpu-perf
description: "Profile and optimize CPU workloads on Linux and macOS. Use for regressions, latency, throughput, CPU or memory cost, Rust code generation, SIMD, thread scaling, and time spent in the kernel or waiting for I/O."
---

# CPU performance

## Start with the whole workload

1. Fix a representative input, a correctness check and the metric the user cares about. Record the best deployed configuration, host, build, worker count and cache state. Time it without a profiler. For a regression, reproduce both revisions on the same host.
2. Measure elapsed time and user and system CPU over the same interval for the whole process tree. Count completed items. Compare one worker with the deployed count. Profile a separate run to find what delays completion. Use [profiling](references/profiling.md) for Linux and macOS commands, blocked time and missing counters or stacks.
3. Estimate how much time the best change could save. Look for work to remove across several functions before tuning one loop. Name the work that should disappear from the next profile. Test the most promising design with a small prototype.

## Choose the next experiment

Read only the guide that fits the evidence.

| What you see | What to test |
|---|---|
| One worker is slow, or cost grows with input size | [Algorithms and limits](references/algorithms.md) covers work per item, representation, measured limits and overlapping stages |
| Allocation, copying, cache misses or rising memory use | [Memory](references/memory.md) covers layout, locality, bandwidth, page faults and NUMA |
| A compute loop dominates | [Rust and SIMD](references/compute.md) covers assembly, branches, vectorization, build settings, LTO and PGO |
| Workers contend for state or scale poorly | [Parallelism](references/parallelism.md) covers actors, lock-free structures, worker pools, false sharing and async tasks |
| System CPU or blocked time is high | [I/O](references/io.md) covers system calls, storage, networking and serialization |
| A service stalls, drops requests or hits a capacity limit | [Services](references/services.md) covers queue delay, load generation and tail latency |
| A GPU stage limits completion | Use [gpu-perf](../gpu-perf/SKILL.md) and the homebased GPU queue for all GPU work |

## Decide what to keep

Use [paired measurements](references/measurement.md) for speed claims and [experiment records](references/experiments.md) for repeated runs or worker briefs. Check every output, compare the full workload against measured noise, and verify the predicted change in a separate profile. Reject missing work or broken resource limits. Report uncertain results as inconclusive.

Reprofile after each win. Stop when the target is met or the remaining changes cannot save enough time to measure. Report the baseline, final result, uncertainty, input, host, limiting factor and correctness evidence. Use the [benchmark checklist](../benchmark-checklist/SKILL.md) for an independent audit.
