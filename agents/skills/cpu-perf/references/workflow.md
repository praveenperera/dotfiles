
# CPU performance

1. Fix a representative input, a correctness check and the metric the user cares about. Record the best deployed configuration, host, build, worker count and cache state. Time it without a profiler. For a regression, reproduce both revisions on one host.
2. Measure elapsed, user and system CPU over one interval for the whole process tree, and count completed items. Compare one worker with the deployed count. [Profile](profiling.md) a separate run to find what delays completion.
3. Estimate the most a change could save. Compare measured throughput with an estimate based on sustained bandwidth and bytes per item, or available cores, clock speed and cycles per item. Remove work across functions before tuning one loop. Name the work that should disappear from the next profile, and prototype the most promising design.
4. Optimize the uncached path first. Eliminate unnecessary work and algorithmic inefficiencies before introducing a cache. Cache when repeated work is intrinsic to the workload. Justify exceptions with measurements.
5. Measure cold and warm performance, cache miss latency, memory cost and invalidation overhead. Verify the end-to-end gain at a realistic hit rate. Track timeouts and dropped work so doing less cannot pass for a speedup.

Read only the guide that fits the evidence:

| What you see | Read |
|---|---|
| One slow worker, or cost grows with input | [algorithms](algorithms.md) |
| Allocation, copying, cache misses, memory growth | [memory](memory.md) |
| A compute loop dominates | [Rust and SIMD](compute.md) |
| Contention or poor scaling | [parallelism](parallelism.md) |
| High system CPU or blocked time | [I/O](io.md) |
| Service stalls, drops or capacity limits | [services](services.md) |
| A GPU stage limits completion | [gpu-perf](../../gpu-perf/SKILL.md) and the homebased GPU queue |

Use [paired measurements](measurement.md) for speed claims and [experiment records](experiments.md) for repeated runs or worker briefs. Check every output, compare the full workload against measured noise, and verify the predicted change in a separate profile. Reject missing work or broken resource limits, and call uncertain results inconclusive.

Reprofile after each win. Stop at the target or when remaining savings are too small to measure. Report baseline, result, uncertainty, input, host, limiting factor and correctness evidence. Audit with the [benchmark checklist](../../benchmark-checklist/SKILL.md).
