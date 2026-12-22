# Report

- Lead with the verdict: faster, slower, better, worse, no measurable difference, or inconclusive.
- Give the number with its unit, the run count, the range, the limiter, and the dataset. For example, "p50 41 ms to 33 ms, median of 7 runs per side, range 32 to 35 ms after, bound by JSON parsing on one core."
- Call the verdict inconclusive when a side ran untuned, the sides are not comparable, or you could not check questions 4 and 7. For a speed or throughput number, also call it inconclusive when you cannot name the limiter. Name the gap.
- Keep a pull request body to one primary number. Put the runs, range, and limiter evidence in a linked artifact or notes file.
