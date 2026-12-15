# Kernel CPU, storage and networking

## Separate time in the kernel from time asleep

High system CPU can come from copying, page faults, filesystem work, locks or scheduling. Low CPU with long elapsed time can mean blocked I/O, a full queue or a slow peer. Trace the path from request submission through completion. Count bytes, calls, retries, queue depth, in-flight bytes and completion time for each stage. Include library and child processes.

On Linux, where available, use `strace -f -c` on a short separate run to rank calls, `pidstat -urdw` for task activity and `iostat -xz` for device activity. Check the selected processes and time window. System call summaries alone cannot establish elapsed wait time. Tracing can dominate short calls. On macOS use Instruments File Activity and System Trace. When tracing is unavailable, time submission and completion separately and record the number of pending operations.

## Test one boundary at a time

| Evidence | Experiment | Check before keeping it |
|---|---|---|
| Small reads, writes or messages dominate | Batch or buffer them. Sweep batch size at fixed total bytes. | First-result latency, partial writes, flush, durability and error handling |
| High system CPU in page management | Compare buffer reuse, first touch and the page-cache policy. Inspect faults, reclaim and lock stacks. | Memory pressure, repeat-reader benefit and realistic cold and warm runs |
| Device idle while callers wait | Vary queue depth at fixed request size. Check serial metadata operations and locks. | Queue delay, memory in flight and actual completed bytes |
| Network throughput stalls | Separate client, server, transport, TLS and storage. Check retries, connection reuse, flow control and peer CPU. | Same payload, compression, encryption, acknowledgements and retry policy |
| Serialization or parsing dominates | Compare a typed representation, streaming or direct encoding with an intermediate tree. | Field order, escaping, precision, malformed input and exact wire bytes |

To isolate a stage, use a local sink, cached input or pre-encoded payload while holding the rest fixed. Restore the real source and destination for acceptance. A fresh process can read warm filesystem pages. Use a dedicated fixture for cold tests. Avoid global cache changes on a shared host.

## Example from blob-beam

In the slow phase of one upload, 60.4% of CPU samples were under a spin lock in the page-cache removal path below `posix_fadvise`. Inspect the kernel stacks before blaming encryption or checksums. In a separate local read comparison at 96 connections and 64 MiB parts, direct reads reduced the share under `filemap_read` from 40.9% to 1.9%. Elapsed time went from 9.6 s to 7.1 s. Sample shares alone do not establish the speedup.

Direct I/O has alignment, tail and filesystem constraints. Test the real read sizes and reuse pattern. A [huge-page experiment](memory.md) on the same project made throughput worse. See `~/code/blob-beam/bench/RESULTS-UPLOAD.md` under “slow phase” and `~/code/blob-beam/bench/RESULTS-READ-PATH.md` under “Direct reads”.
