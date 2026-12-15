# Estimate the gain before implementation

## Find work that grows

Choose the unit that must reach the user, such as a decoded record or completed request. Count input items, output items, bytes, allocations, lookups, comparisons, retries and instructions where available. Divide by completed units only after reconciling errors and skipped work. If versions count units differently, compare common totals or fix the denominator.

Run the same case with one worker and the deployed count. Then double one dimension at a time, such as rows, distinct keys, record width or nesting depth. Keep skew and the distribution of common cases realistic.

- If comparisons per item rise with rows, check repeated scans, sorting in a loop or rebuilding an index. Include construction, updates and invalidation when the user pays for them.
- If several expensive functions walk the same tree, try a packed representation, stable IDs, bitsets or projections. Price conversion at both ends. Verify identity, ordering and bounds.
- If the same value is recomputed, move it to the owner that knows its lifetime. Key reuse by all inputs that change the result. Measure cold misses, invalidation and retained bytes.
- If cost is stable per item, estimate whether computation, memory traffic or waiting sets the limit before changing the loop.

### Evidence from TLA

On PaxosCommit RM2, a roughly 54× elapsed gap remained with one thread. Hashing, membership, invariant checks and copying all walked general values. The generated checker mixed three words for a fingerprint and tested set membership with a bit. Callgrind counted 424 billion instructions against 4.82 billion. The estimates of 27,800 versus 284 instructions per successor used different successor counts (15,242,979 versus 16,959,159). Do not present their ratio as an exact comparison. The profiling builds also differed. See `~/code/research/gpu-kernels/tla-gpu-model-checker/decisions.md`, “value representation”.

## Bound the return

For a serial stage taking fraction f of elapsed time, speeding that stage up by s gives at most `1 / (1 - f + f/s)` if all other costs stay fixed. Halving 20 ms of a 100 ms run saves 10 ms. Even deleting the stage cannot reach 70 ms. If the target requires more, change the algorithm or remove work across stages.

Estimate optimistic stage times from required bytes divided by sustained bytes/s and required operations divided by sustained operations/s. Match thread count, data type, cache level, read/write mix and instruction mix. For example, streaming 800 MB at 40 GB/s takes about 20 ms. If computation needs 12 ms, the larger estimate is 20 ms with perfect overlap. Adding the two assumes no overlap. Dependent loads, branches and synchronization can dominate both. Treat these as estimates. If a run beats one, check traffic, reuse, units and the measured rate.

For a pipeline, measure startup, steady throughput and drain separately. Replace a stage with replayed output of the same size and layout. Keep downstream work and synchronization intact. This diagnostic can change cache behavior. Never count it as a production win.

In the Villa loader study, the wait meter showed 4–8% of a step. Four workers took 0.195 s per step and removing all data work took 0.196 s. There was no measurable reason to add workers. See `~/code/private-workbench/ops/vesuvius/villa-train-bench/README.md`, “Not data-bound”.
