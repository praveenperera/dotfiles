# What changed the result

These observations come from one busy Ryzen 9 9950X running Linux. Repeat the relevant comparison on the target hardware.

- [Selective allocation](https://github.com/praveenperera/research/blob/master/dev-infra/blood-vs-rust/defaults-2026-12-23.md#selective-rust-allocation). The experimental per-thread allocator took 11.8 ms of CPU against 35.1 ms with mimalloc. Keeping one in 64 temporary vectors alive made it 27% slower than mimalloc. Test the lifetime distribution before adopting a pool. The prototype has unreviewed unsafe code.
- [Solver tuning](https://github.com/praveenperera/research/blob/master/dev-infra/blood-vs-rust/solver-trial-2026-12-23.md). Reusing unchanged prefixes, grouping adjacent work and avoiding atomic updates for one worker helped. Compare full outputs on sizes outside the tuning set.
- [Builds](https://github.com/praveenperera/research/blob/master/dev-infra/blood-vs-rust/builds-2026-12-23.md). Solver release edits took 502 ms with default Cargo settings and 303 ms with incremental compilation. Clean builds and unchanged builds answered different questions. Both programs were small.
