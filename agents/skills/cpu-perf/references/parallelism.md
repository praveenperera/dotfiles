# Parallel work and asynchronous tasks

## Locate the scaling limit

Fix the total work. Test one worker, a few intermediate counts, physical cores and the production count as appropriate. Check the actual CPU allocation, affinity, container quota, throttling, simultaneous multithreading and heterogeneous cores. A machine's logical CPU count can exceed what the job can use.

Record elapsed time, user and system seconds, completed units, peak tree memory and per-worker work. For a fixed batch, speedup at N workers is `T1/TN` and efficiency is `T1/(N × TN)`. For a service compare sustainable throughput at the same latency and failure limits. Keep changes to worker count separate from changes to total offered work.

| Observation | Next test |
|---|---|
| CPU seconds per item increase sharply | Count pool creation, nested library threads, queue operations, retries and copies. Compare an outer pool with single-threaded inner calls against the reverse. |
| Several workers finish early | Record the largest chunk and last finisher. Test smaller chunks or work stealing, including scheduling and merge cost. |
| Workers block on a lock | Measure acquisition wait, hold time and owner activity. Move expensive work outside the critical section or test local accumulation followed by a merge. Check ordering and consistency. |
| CPU stays high on atomics or adjacent counters | Compare private counters merged once with shared updates. For distinct fields, separate writers onto different cache lines as a diagnostic. For one shared value, padding cannot remove contention. |
| Throughput flattens at a stable transfer rate | Check [memory bandwidth and NUMA placement](memory.md) before increasing concurrency. |
| Tasks wait while runtime threads are busy | Measure enqueue-to-first-poll delay and longest poll. Isolate blocking calls or CPU-heavy work in a bounded pool. Measure handoff cost and queue growth. |

Count total runnable workers across processes, async runtimes, Rayon, OpenMP and numerical libraries. Inspect the actual thread count. Set thread limits before pool creation. Check startup separately from steady state and include process teardown, result transfer and the final merge. Bound work in flight by bytes if item sizes vary. Preserve cancellation, backpressure and ordering.

## Example from Kimimaro

The library created a fresh process pool for each skeletonization call. On 20 slabs, eight processes took 14.8 s and one took 3.2 s. That initial unpaired probe justified testing persistent outer workers with serial inner calls. The stock parallel path also returned tracks in varying order.

In six paired comparisons, the six-worker implementation was 6.21× faster than stock and 1.23× faster than an existing parallel implementation. Report both. The serial reference matched all 384 keys byte for byte. The stock default matched as a multiset. A separate single-run scaling probe measured 2.21 GB peak physical footprint at six workers and 2.99 GB at eight against a 3 GB limit. Those probes used a different host load. Keep them separate from the paired results.

See `~/code/research/gpu-kernels/metal/tracks-mac/decisions.md` under “spawning Kimimaro pools” and `~/code/research/gpu-kernels/science-puzzle-prizes/vesuvius-tracks-mac-2026-11.md` under “Speed”.
