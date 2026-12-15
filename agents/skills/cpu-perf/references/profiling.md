# Find where elapsed time goes

## Establish the measurement boundary

Start a clock at the point where the user starts waiting. Stop after the last required result, write, flush or acknowledgement. For a long-lived process, take counter differences at those same boundaries. Account for queued work that crosses a boundary. For a command, wait for its workers to finish. A parent that exits after scheduling work gives an invalid time.

Use the shell's `time` on a foreground command for a first look at elapsed, user and system seconds. Check that the shell reports the needed children. For an existing service or detached workers use per-process deltas or an isolated job's counters. Include workers that exit during the window. Avoid adding a child's CPU twice when the parent already reports reaped children. Record any missing processes.

`(user seconds + system seconds) / elapsed seconds` estimates average busy cores. For example, 24 user seconds and 6 system seconds in 10 elapsed seconds means 3 busy cores. It does not tell you whether one worker blocked the others. Do not subtract summed CPU seconds from elapsed time to calculate waits.

| Observation | Separate these causes |
|---|---|
| Mostly user CPU | Compare work per item at one and many workers. Inspect computation, copying and allocation. |
| Mostly system CPU | Check [I/O](io.md), page faults, contention and scheduling. A spinning lock can consume CPU. |
| Fewer busy cores than expected | Check quotas and affinity, then trace blocked time, wakeups and queue depth. A serial stage and a saturated disk can look alike. |
| Many busy cores with flat throughput | Check retries, spinning, memory traffic and duplicated work across workers. |

## Linux

Check the actual environment first. The presence of `perf` does not establish access. Set `scratch` to an existing task scratch directory and `bin` to the absolute path of the optimized program. Pass the baseline arguments as positional parameters. Keep the normal working directory.

```sh
perf stat -e cycles,instructions -- true
perf stat -e task-clock -- true
perf stat -e cycles,instructions,branches,branch-misses -- "$bin" "$@"
perf record -o "$scratch/perf.data" -e cycles --call-graph dwarf -- "$bin" "$@"
perf report -i "$scratch/perf.data" --stdio
```

- Check event coverage. If counters are multiplexed heavily, repeat with smaller groups. Compare the same event on the same CPU family and core type. Generic cache events vary by CPU.
- Confirm that the hot stacks reach application functions and the expected workers. Match symbols to the exact binary. For Rust see [build settings](compute.md). With frame pointers throughout the hot path, try `--call-graph fp`. If stacks end in libraries, inspect callers and self time. Inclusive samples overlap. A flame graph's width is sample weight, not elapsed order.
- When hardware events fail but software sampling works, repeat the recording with `-e cpu-clock`. A successful counting probe does not guarantee recording access. For blocked work, use scheduler events where available or log enqueue, start, block, resume and completion times.
- If both probes fail, record the restriction. On Forge both probes failed with `perf_event_paranoid=4` in one session. Check the current session. Check available tools with `command -v valgrind`, `command -v samply` and `test -x /usr/bin/time`. None was available in that session. Use stage timers, work counters or a small deterministic Callgrind case if installed. Do not change host policy to collect a profile.

## macOS

Use Instruments Time Profiler on an optimized build with matching symbols. Check the process and thread filters, include child processes and inspect self time. Use System Trace to line up waits, wakeups, migrations and activity on performance and efficiency cores. For allocations, use Allocations on a short representative window. Repeat final timings without Instruments. Record power mode and thermal drift for sustained runs.

## When the profile is weak

Time the boundaries around each suspected stage. Count completed items and bytes at the same points. Double one input dimension, change worker count or replay a recorded stage output. Check which cost changes. Keep counters per worker and merge after the timed loop if shared counters perturb it.

For instruction counts on a small CPU-only case, use `valgrind --tool=callgrind --callgrind-out-file="$scratch/callgrind.out" "$bin" "$@"`, then `callgrind_annotate "$scratch/callgrind.out"`. Check output parity. Report simulated instruction counts separately from native elapsed time. If the tool needs a different CPU target, measure both builds outside the tool and qualify any attribution.

In the [TLA study](algorithms.md), Valgrind could not execute the native GFNI instructions. The x86-64-v3 profiling build took about 30.8 s against 26.9 s native on a busy host. The counts helped identify repeated work. Those timings could not establish a deployment speedup.
