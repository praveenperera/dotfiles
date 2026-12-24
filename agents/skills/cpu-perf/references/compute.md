# Rust builds, compute loops and SIMD

## Reproduce the binary first

Record the actual build command, `rustc -Vv`, target, features, profile, allocator, linker and relevant environment overrides. Check the workspace root and Cargo configuration. A debug dependency, a different backend or a portable fallback can explain a regression. For a regression across revisions, hold the toolchain fixed first, then vary it separately.

For an optimized profiling copy of a release binary, adapt the production command. Keep separate target directories so experiments do not replace the baseline.

```sh
CARGO_TARGET_DIR="$scratch/profile" CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
  CARGO_PROFILE_RELEASE_STRIP=none cargo build --release --locked --bin "$name"
```

Check symbols and stack quality before a long recording. If needed, append `-C force-frame-pointers=yes` to the effective flags for a separate build. Preserve the project's other flags. Compare with production outside the profiler. Use the original production settings for the final claim.

## Inspect the executed code

1. Find the hot caller and actual dispatch path. Generic functions can have several specializations or disappear through inlining. Use `perf annotate` on the sampled binary, a matching disassembler such as `llvm-objdump -d --demangle`, or Instruments' disassembly. A compiler listing can differ from the final linked code with LTO.
2. Compare instructions, cycles, branches and misses per completed item. A low instruction count can hide a long dependency chain. A high miss percentage on a rare branch may cost little. Check absolute counts and time. Change input order while keeping its distribution to test predictability.
3. Look for repeated bounds checks, scalar library calls, spills, conversions, gathers and reductions that serialize iterations. Try slices of known equal length, chunks with an explicit remainder, independent accumulators or moving invariants out of the loop. Keep safe indexing unless measurements justify a different design.
4. Verify that the instructions changed in the deployed path and the same workload got faster. If time moves to loading data, use [memory](memory.md).

## Choose vector code by measured benefit

Start with the standard library or a tuned implementation and inspect autovectorization. Try explicit SIMD only when the loop still matters. Compare the actual x86 or Arm path with the portable implementation. A local `target-cpu=native` build can estimate headroom. It can also emit unsupported instructions on other hosts. Preserve the shipping target and runtime dispatch where required.

On Rust 1.101 or later, you can combine `#[inline(always)]` and `#[target_feature]`. Keep the runtime check at the dispatch boundary. Inspect the specialized caller to see whether the helper call disappeared.

Test zero length, lengths just below, at and above vector width, odd offsets, large arrays and the scalar tail. Check overflow, rounding, fused operations, NaNs and signed zero where the contract requires them. Parallel reductions can change order. Verify the worst item and final output. Time both short calls and sustained runs because dispatch overhead and clock changes can reverse the result.

## Compiler experiments

- On Rust 1.101 or later, try `#[optimize(speed)]` for a hot function in a size-optimized build or `#[optimize(size)]` for cold code in a speed-optimized build. These hints have no effect at `opt-level = 0` in 1.101. Compare executable size and end-to-end time. Use `#[optimize(none)]` to debug one function in an optimized build.
- Compare the deployed optimization level with one alternative at a time. Try thin LTO when hot calls cross crate boundaries. Try fewer codegen units when inspection shows missed optimization. Measure binary size, build cost, startup and steady state as relevant. Check any effect on instruction cache behavior.
- For profile-guided optimization (PGO), use a representative training mix separate from the evaluation inputs. Build with `-C profile-generate=<absolute-directory>`, run the instrumented program on that mix, and merge fresh raw profiles with the matching LLVM toolchain's `llvm-profdata merge`. Rebuild the same sources and features with `-C profile-use=<absolute-file>`. Inspect missing or stale profile warnings. Time the final build on held-out cases, including rare paths. Discard results from the instrumented build.
- Retain the simplest configuration that meets the target. Record hardware and deployment constraints with the result. Check another target before claiming a general win.
