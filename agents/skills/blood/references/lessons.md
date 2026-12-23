# Lessons from Bloodground

Use `blood guide language` for syntax. Write `let i: u64 = 0` and update it with `i += 1`. Use `mut` at mutable call sites and `move` to transfer ownership. Check `blood guide ownership` before storing or returning a borrowed view.

Use `needs` for services and `fails` for expected errors. Propagate failures with `?` or handle them at the boundary. A service provider supplies the implementation. See `blood guide effects`. Keep parsing and computation separate from the code that reads and writes files.

## Worked examples

- [Solver](https://github.com/praveenperera/bloodground/tree/master/blood-zeckendorf/solver/src). Selecting a borrowed row with an if expression copied the entire row on every lookup in an early build. Inspect copies in hot loops. In `solve.blood`, replacing the current row before allocating the next frees the oldest row. Test peak memory separately from answers.
- [Checker](https://github.com/praveenperera/bloodground/tree/master/blood-zeckendorf/checker/src). Recompute the legal moves independently. Change a bit, padding and file length to test rejection. Sample checks can miss errors.
- [Speaker scores](https://github.com/praveenperera/bloodground/tree/master/blood-speaker-diff/src). Use integer time units. Test overlapping turns from the same speaker, empty references and tiny denominators that can overflow a scaled percentage.
- [Graph audit](https://github.com/praveenperera/bloodground/tree/master/blood-graph-audit/src). Distinguish a completed search from a search stopped by a cap. Preserve an example path for a failed check.
- [Research index](https://github.com/praveenperera/bloodground/tree/master/blood-research-index/src). Test writes in a temporary Git repository. Check that a read-only run leaves files unchanged. Include Unicode and unusual paths.

For a kept research tool, record the compiler version and check output against a reference, known answers or an independent checker. For performance work follow the relevant performance skill. Compare the same input, output and worker count. Measure an optimized binary separately from compilation.

## Optimizing a solver

Time real edits with `blood build --release` when the goal is runtime. A fast development build or an unchanged rebuild does not tell you how many optimized variants you can test. Count distinct candidates that pass the output check. Exclude builds with profiling code.

In the Zeckendorf solver, processing groups of positions together and precomputing repeated moves cut more CPU time than small loop changes. Look for repeated work across adjacent items before expanding a hot loop by hand. For one worker, measure the cost of splitting tasks. If a job owns whole words in a packed array, distinguish those from boundary words shared with other jobs before changing atomic operations.

Recheck the full output on a size you did not tune for and with multiple workers. On a busy host, alternate runs on the same core and report process CPU time alongside elapsed time.

## When another implementation is faster

Compare the work done before blaming code generation. In the solver, the Rust version reused unchanged prefixes, processed four bits together and used plain words with one worker. Porting these choices helped Blood. Grouping alone initially saved no time because setup built too many plans. Measure setup separately and include it in the final time. Try building only what the run needs. Tune batch sizes locally.

Separate two questions. Equal time with independent agents measures what each produced under that budget. Giving one agent the faster source and extra time tests how much of the gap it can close. Report both results separately.

Check the installed version's [runtime defaults](https://github.com/anomalyco/blood/blob/v0.0.19/docs/blood-defaults.md). Blood 0.0.19 stores strings up to 23 bytes inline, caches small allocations per thread and targets AVX2 on x86-64 by default. For a fair explanation of a speed difference, check string ownership, allocator, CPU target and map hashing. Use SecureMap for untrusted keys. Report default settings first and vary one choice at a time when investigating a gap.

## Text, buffers and arithmetic

- When the program needs owned strings, start with standard strings and measure the actual byte lengths. In Blood 0.0.19, storing two million 16-byte lines took three allocations total. At 48 bytes each, it took two million string allocations. Check with `blood profile --alloc --release`. If the input stays alive, compare borrowed keys before copying each row.
- For fixed, unquoted rows, try `std.bytes.find_byte` and parse borrowed slices. Blood's `split` creates a vector per row. Use a CSV parser when fields can contain quoted delimiters or line breaks.
- When buffers stay local, try reserving one vector per live slot, then clearing and resizing with zero fill. If ownership requires fresh allocations, preserve that requirement in tests. Measure batch size and the distribution of sizes. Blood 0.0.19 caches only 32 blocks per thread for 129–192 byte payloads. A burst of 256 can still cause many host allocations. The faster experimental runtime in the paired runs is not installed.
- In hot numeric loops, first prove a bound on the sum and all intermediate values. For squared distances of bytes from 127, each term is at most 16,384. Check once that the length is at most floor(u64::MAX / 16384). Then `std.u64.wrapping_add` cannot wrap and allowed LLVM to vectorize this loop. Keep checked arithmetic when the bound is unknown.
- For large, stable local files, compare `std.sys.Fs.read` with `std.sys.Fs.mmap_ro_os(std.path.OsPath.from_str(path))?`. Use `view_of()` while the map is live and close it with `close()?` on every path. Avoid mapping files that can be truncated during the read. Measure user and system CPU separately to distinguish computation from file access.

See the [paired runs](https://github.com/praveenperera/research/blob/master/dev-infra/blood-vs-rust/defaults-2026-12-23.md) for inputs, CPU time, memory and limits.
