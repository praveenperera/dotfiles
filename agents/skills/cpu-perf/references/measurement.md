# Compare two versions

## Define a valid run

Select the metric and direction, smallest useful improvement, correctness rules and resource limits before timing. Save the input identity, executable hashes, build commands, dependencies, environment, host, thread settings and load. Give each version its own output directory. Verify that both versions actually executed the intended path. For a service, use [request accounting](services.md).

- Separate fresh-process startup, first use in a loaded process and repeated warm calls. State which caches are warm. For an example see `~/code/private-workbench/experiments/plainsong-speakrs-cpu-bench/harness/runner/run_bench.sh`. Its fresh process does not imply cold storage.
- Use a monotonic timer with enough resolution. For tiny operations, batch realistic independent inputs and consume the results. Include setup and teardown when the user pays for them. Verify that the optimizer cannot remove the measured work.
- Compare against an audited reference. Check all keys, counts, shapes, ordering, status codes and worst errors as applicable. Use multiset equality only when order is irrelevant and duplicates count. For approximate outputs set tolerances from the application. Check rare cases and the downstream result.
- When a new approximate check could miss an important defect, feed it a known-bad output. In the Vesuvius tracks study, zeroing a 32³ block passed the loose geometry check. Both exact bytes and multiset checks caught it. See `~/code/research/gpu-kernels/science-puzzle-prizes/vesuvius-tracks-mac-2026-11.md`, “Negative controls”.

## Pair runs on the same machine

1. Freeze the reference A and candidate B. Warm both according to the workload. Keep competing timing jobs off the same CPU. Record thermal state, CPU placement, quota, host load and any swapping. Reproduce production placement for the final run.
2. Compare A with itself in the same schedule to estimate variation. If the apparent gain changes with order, investigate cache carryover, startup and clock drift. Restore equivalent state between runs.
3. Alternate pairs AB then BA, repeating the ABBA block. Use at least five runs per version as an initial comparison. Plan a larger fixed confirmation set for close results. Do not keep sampling until the result passes. Treat repeated calls inside a single process as one cluster when they share state.
4. Check each run's output outside the timed section where appropriate. Record failures. A wrong answer or timeout is an outcome. For unrelated measurement failures, explain the exclusion and rerun the full pair. Never drop a slow run merely for being slow.
5. For elapsed time or cost, calculate A/B within each pair. For throughput use B/A. Above 1 means improvement. Report individual version medians and ranges, pair count, paired estimate and uncertainty. The ratio of two medians can differ from the median paired ratio.

## Interpret uncertainty

Use the project's documented interval method. For independent, reasonably symmetric paired ratios, a two-sided 95% t-interval for the mean is `mean ± t(0.975, n−1) × sample_sd / sqrt(n)`. For a median, use an interval for the median, such as resampling whole independent pairs with enough observations. State the estimator and method. A mean interval does not describe the median. Strong drift, outliers or too few independent samples can make either estimate unreliable. Inspect the ordered pairs and repeat under controlled conditions.

A six-pair Linux CPU comparison gave a median ratio of 1.109× and a reported 95% interval of 0.911–1.150×. The interval included a slowdown. The result was inconclusive. See `~/code/private-workbench/ops/vesuvius/tracks-mac/ab-results/linux/runs/cpu-def/result.json`.

- **Keep** when the full result clears measured noise and the agreed improvement, uncertainty supports the claim, and all behavior and resource limits hold. Confirm the final build without a profiler.
- **Reject** when behavior or resource limits fail, or a reliable measurement rules out a useful gain. Report any deliberate change in output separately.
- **Inconclusive** when the interval spans both a useful gain and no gain, the baseline is unstable, or work, outputs or load are unverified. Name the missing evidence. A diagnostic run can guide a decision without proving a speedup.

For repeated comparisons inspect `~/code/gpu-ab/crates/gpu-ab-core/src/`. The Rust modules `freeze.rs`, `schedule.rs`, `stats.rs` and `verdict.rs` cover binary identity, paired order, mean-ratio intervals and acceptance. Review their assumptions before reuse. The GPU runner checks GPU activity and can reject a CPU-only run. Use the existing CPU benchmark first.
