# Memory and data layout

## Separate allocation, footprint and traffic

Measure allocation calls, requested bytes, retained bytes and peak footprint separately. A program can allocate heavily with a small peak, or retain a large pool without allocating during the run. Count copies and bytes touched per completed item. A move of a Rust Vec handle does not copy its buffer. A clone of its elements can.

| Evidence | Small discriminating test | What can invalidate the gain |
|---|---|---|
| Many short-lived allocations | Reserve a known size, reuse a worker-local buffer or borrow a slice | Retaining the largest request in every worker |
| Large copies between stages | Pass a view or write directly into the final buffer | Retaining a large parent through a small view, changed ownership or lifetime |
| Only a few fields are read from each record | Split hot fields into contiguous arrays and sweep working-set size | Packing cost, extra passes or slower whole-record operations |
| Long chains of dependent loads | Replace pointers with dense indices, batch independent probes or sort by locality | Reordering externally visible output or adding sort time |
| Scaling stops as bytes/s flatten | Compare with a stream of the same size and read/write mix, then reduce passes or block the data | Counting logical payload as actual DRAM traffic |

Sweep sizes below and above the relevant caches while holding useful work per item fixed. Separate first touch from warm reuse. A jump near cache capacity suggests locality. Confirm it by changing layout or blocking. Vary stride and alignment if powers of two alone regress. High miss counts with low bandwidth can indicate latency on dependent loads. More threads will not remove the dependence.

## Pages and placement

- Split minor from major faults. First writes to fresh pages can consume system CPU even with no storage reads. Check mapping, zeroing and reclamation before changing the allocator. Include initialization in end-to-end timing.
- On multi-node Linux hosts, inspect `lscpu`, `numactl --hardware` and `numastat -p PID` where available. Compare one node with the deployed placement. Test first touch by the worker that uses the data. A serial initializer can place pages remotely. Include cross-node merges and memory limits.
- A larger page size can reduce address translation work and increase compaction. Check both before drawing a conclusion. In blob-beam, huge pages on fragmented memory led to 17.8 million failed compaction attempts out of 18.2 million stalls. Throughput fell from 2.64–2.67 to 2.07–2.44 GiB/s. See `~/code/blob-beam/bench/RESULTS-READ-PATH.md`, “Transparent huge pages”.
- If independent writers slow each other, use the [false sharing test](parallelism.md). If system CPU dominates, check the [page cache](io.md).

## Count the whole tree

For Linux, summed proportional set size (PSS) divides shared pages among mappings. Summed resident set size (RSS) can count the same pages many times. On macOS, report physical footprint by name. Do not compare unlike metrics as if they were identical. For short peaks use an appropriate high-water counter or instrument the allocation site. Periodic sampling can miss them.

Existing examples under `~/code/private-workbench/ops/vesuvius/tracks-mac/` are `ab-results/linux/treemem_linux.py` and `treemem.py`. They sample every 250 ms and account for reaped descendants. Check that workers are joined. Avoid these wrappers for timing short commands. For a service window, see the counter differences around a barrier in `~/code/covescan/crates/covescan/src/prefix_resource.rs`. Its process totals exclude other processes.
