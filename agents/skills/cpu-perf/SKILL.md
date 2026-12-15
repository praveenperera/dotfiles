---
name: cpu-perf
description: "Profile and optimize CPU workloads on Linux and macOS. Use for latency or throughput regressions, algorithm and data layout changes, SIMD, thread scaling, and time spent waiting on locks or I/O."
---

# CPU performance

## Find the limit

1. Fix a representative input, the output check and the user-visible metric. For a service, fix the offered load and count completions, failures and timeouts. For a batch, check the number of items and the slowest common cases. Record the production build, CPU, thread count and cache state. Use the best working configuration as the baseline.
2. Time the whole operation without a profiler. Compare elapsed time with process CPU time across all threads. CPU seconds divided by elapsed seconds gives the average number of busy cores. One busy core can mean serial work or many threads taking turns. Inspect the timeline before choosing a fix.
3. Profile a separate run. On Linux start with `perf stat` and `perf record -g` plus `perf report` on an optimized build with symbols. Check that stacks reach application code. On macOS use Instruments Time Profiler and System Trace. CPU samples omit blocked time. For gaps, trace waits and wakeups or time the stages around them. If counters are unavailable, vary one input size, working set or thread count at a time to separate possible causes.
4. Find the work that delays completion. A hot worker can run entirely in parallel with a slower stage. For a mixed pipeline, use [gpu-perf](../gpu-perf/SKILL.md) for GPU work and run it through the homebased GPU queue.

## Choose the experiment

Rank ideas by the time they can save on the full workload. For serial stages, cutting a 20 ms stage in half saves 10 ms on a 100 ms run. For overlapping stages, replay a recorded intermediate result or bypass the stage and measure the change. Label this estimate separately. A run that skips work cannot establish a speedup.

First try to remove repeated work, change the algorithm, or reuse a result with the correct key and lifetime. If the target requires removing more time than the stage costs, change the design or look elsewhere. Test the most promising design with a small prototype before tuning individual instructions.

| Evidence | Next experiment |
|---|---|
| Cost grows faster than the input | Count comparisons, scans and retries as input doubles. Try an index, a single pass or a different algorithm. Include index construction in the time when users pay for it. |
| Allocation or copying dominates | Measure allocations and bytes per item. Try borrowing, reserving once or reusing a buffer. Check peak memory and retained capacity after a large input. |
| Speed falls when data leaves cache | Vary the working set. Compare bytes per second with sustained bandwidth for a similar access pattern. Try contiguous storage, smaller records or blocks. For dependent pointer loads, test locality even when bandwidth is low. |
| A compute loop dominates | Inspect optimized assembly for the actual target. Check vectorization and branches against real data. Compare with a tuned library. Test short inputs, vector tails and the portable path. |
| More threads give little gain | Compare one thread, physical cores and the deployed count. Check CPU quotas, nested pools, lock waits, uneven chunks and shared writes. Try local accumulation and one merge. Measure the merge too. |
| Threads wait for I/O | Count calls and bytes per call. Test batching or bounded overlap. Keep flush, durability and backpressure behavior intact. |

## Decide what to keep

- Compare fixed baseline and candidate binaries on the same host. Match production cache conditions and keep competing benchmarks off the machine. Repeat the baseline against itself to measure noise. Alternate run order across pairs, with at least five runs per version for a performance claim. Watch for thermal drift and changes in core placement.
- Check every timed output against the reference, including counts, ordering where required, and worst errors for approximate results. Reject missing work. Report changed behavior separately.
- Keep a change only when the full workload improves beyond noise and meets the correctness and resource limits. Recheck the final build without tracing. Report the median, range, input, run count and limiting factor. Use the [benchmark checklist](../benchmark-checklist/SKILL.md) to audit a claim.
- For repeated experiments, record the hypothesis, predicted gain, result and decision in `_scratch/<task>/LOG.md`. Include the host, commit and command. Keep durable findings and rejected ideas with evidence in the project's topic under `~/code/research`. Put reusable commands in `~/code/private-workbench`. Reprofile after each win. Stop when the target is met or the remaining gains are below measurement noise.
