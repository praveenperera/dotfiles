# Service latency and capacity

## Fix the load before changing the server

Define the request mix, payloads, cache state, warmup, arrival schedule, concurrency limit, deadline, retries and measurement window. Keep the generator and server resource measurements separate. Check client CPU, connection limits and network capacity. A generator that cannot submit the promised rate invalidates a capacity claim.

Use fixed offered load to compare cost and latency. For capacity, step through rates around saturation and repeat near the highest rate that passes every limit. Keep the step duration long enough to expose periodic work and backlog growth. Use a fixed client population only when that matches the real workload. A client that waits for each reply before sending the next request reduces load during stalls.

## Account for every request

- Record scheduled, submitted and missed submissions. Track attempts separately from logical requests so retries cannot hide failures. Assign each submitted attempt one terminal outcome such as success, rejection, other failure, timeout or cancellation. At the boundary count outstanding work and identify late completions separately. Reconcile totals by request ID.
- Capture scheduled arrival, actual send, server admission, start of work and completion where possible. Use monotonic intervals within one clock domain. Report generator delay, queue wait, execution and end-to-end latency. Measuring only from send can hide a generator stall. Avoid subtracting unsynchronized host clocks.
- Report successful throughput, rejection and timeout counts, latency percentiles with their sample counts, longest stall and backlog trend. Include the population used for each percentile. Check short windows and expensive request classes. A low p99 for successes can hide rejected work.
- Compare CPU seconds and allocated bytes per successful request only at matched load with complete outcome counts. Check queue bounds, memory, latency and response correctness before accepting lower CPU cost. A larger queue can move failures into timeouts.

## Case study from CoveScan

At 10,240 requests/s a roughly 70 ms stall filled a 344-slot admission limit in 32.8 ms. With no departures, 344 slots absorb about 33.6 ms at that rate. All latency checks passed while 139 requests received HTTP 503. Check admission and the longest stall before tuning the handler.

With symbols available, the team could test specific predictions at the same offered rate.

| Change | Expected evidence | Measured server CPU |
|---|---|---|
| Resolve previous outputs once in snapshot preparation | Per-request store reads and the repeated lookup disappear | 21.97 s to 20.85 s |
| Serialize a typed response directly | JSON value-tree construction disappears, allocator share falls | 20.85 s to 18.2 s |
| Change allocator | Check the whole response distribution again | 17.33 s, rejected after a 2.2 s stall despite 4.8% lower CPU |

The first two changes preserved wire bytes. The allocator result shows why cost and service quality need separate limits. See `~/code/covescan/_plans/covescan/decisions.md`, decisions 122, 124 and 125, and `~/code/covescan/crates/covescan/src/prefix_resource.rs` for counter snapshots.
