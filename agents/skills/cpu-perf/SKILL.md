---
name: cpu-perf
description: "Profile and optimize CPU workloads on Linux and macOS. Use for regressions, latency, throughput, CPU or memory cost, Rust code generation, SIMD, thread scaling, and time spent in the kernel or waiting for I/O."
---

# CPU performance

1. Fix a representative input, a correctness check and the metric the user cares about. Record the best deployed configuration, host, build, worker count and cache state. Time it without a profiler. For a regression, reproduce both revisions on one host.
2. Measure elapsed, user and system CPU over one interval for the whole process tree, and count completed items. Compare one worker with the deployed count. [Profile](references/profiling.md) a separate run to find what delays completion.
3. Estimate the most a change could save. Remove work across functions before tuning one loop. Name the work that should disappear from the next profile, and prototype the most promising design.

Read only the guide that fits the evidence:

| What you see | Read |
|---|---|
| One slow worker, or cost grows with input | [algorithms](references/algorithms.md) |
| Allocation, copying, cache misses, memory growth | [memory](references/memory.md) |
| A compute loop dominates | [Rust and SIMD](references/compute.md) |
| Contention or poor scaling | [parallelism](references/parallelism.md) |
| High system CPU or blocked time | [I/O](references/io.md) |
| Service stalls, drops or capacity limits | [services](references/services.md) |
| A GPU stage limits completion | [gpu-perf](../gpu-perf/SKILL.md) and the homebased GPU queue |

Use [paired measurements](references/measurement.md) for speed claims and [experiment records](references/experiments.md) for repeated runs or worker briefs. Check every output, compare the full workload against measured noise, and verify the predicted change in a separate profile. Reject missing work or broken resource limits, and call uncertain results inconclusive.

Reprofile after each win. Stop at the target or when remaining savings are too small to measure. Report baseline, result, uncertainty, input, host, limiting factor and correctness evidence. Audit with the [benchmark checklist](../benchmark-checklist/SKILL.md).
