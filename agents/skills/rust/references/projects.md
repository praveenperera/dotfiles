# Rust projects

## Starting a project

Follow the repository's toolchain, lockfile, features and target rules. Start with one package. A thin binary and a library can share that package. Keep code that changes together in modules.

Follow the [shared Rust defaults](../../../instructions/common.md#rust). Use [mimalloc](../../cpu-perf/references/rust-allocators.md) for new executables on supported targets. Preserve existing allocator choices. Libraries leave the global allocator to the executable.

## Collections and repeated work

- For repeated keys, look up a borrowed key and create an owned key only on a miss. When the input outlives the map, consider borrowing the keys throughout. Prefer `ahash::AHashMap` and `AHashSet` for fast hashing of trusted keys. Keep the standard randomized hasher for untrusted keys.
- For many short owned strings, consider `compact_str::CompactString`. For lists that usually hold a few items, consider `smallvec::SmallVec`. Both can allocate when they outgrow inline storage. Check typical lengths and the cost of moving larger values. Use existing project types when they fit.
- For repeated batches, create a buffer once and clear it between batches. Cap reservations based on external input. Move setup such as compiling a pattern outside the loop. For repeated searches, consider building an index when the data changes.
- If the project uses Bloodlust, apply `no_alloc` or an allocation budget to the operation that must stay within the limit. Include a test that exceeds the limit. Use `Scratch` for a fixed storage limit when the installed version supports it. Compare with a reused vector before claiming a speed gain.

## Workspaces and builds

Split a crate when it has a clear owner, a useful independent test or a stable boundary below a frequently edited caller. A chain of tiny crates can increase rebuild time. Check which tests, features and dependencies move with the code. A dependency does not inherit the caller's `cfg(test)`.

For a new virtual workspace set `resolver = "3"`. Put profiles and common lints at the workspace root. Members inherit workspace lints with `workspace = true` under `[lints]`. Check that the intended members opt in.

Keep host linker paths, cache wrappers and CPU flags out of portable templates. Preserve target settings such as Android page alignment. Start with Cargo's default profiles. Validate the shipping profile separately when overflow checks, panic behavior or target features matter.

Use a CPU baseline that all deployment targets support. Use runtime dispatch for optional SIMD on mixed hardware. Reserve `target-cpu=native` for builds confined to compatible machines. Compare [CPU and release profile changes](../../cpu-perf/references/compute.md) one at a time on the same input. Check output, runtime, build time and binary size.

When adding a dependency, inspect the enabled features with `cargo tree -e features` and duplicate versions with `cargo tree -d`. For size-sensitive binaries, compare the final release files with the same target, profile and symbol settings. Count separately shipped libraries and assets too.

For distributed binaries built with Cargo 1.101 or later, consider [`trim-paths = "object"`](https://doc.rust-lang.org/cargo/reference/profiles.html#trim-paths) in `[profile.release]` to remove local paths from compiler output. Check that crash reports and profilers still resolve source lines. Paths the application embeds explicitly can remain.

For slow builds, follow the [cpu-perf Cargo guide](../../cpu-perf/references/rust-builds.md).

## Recurring checks

- Reuse the project's just, Cargo or xtask commands. During edits, select the affected package and test. Check the test name and result. A filter that matches nothing can exit successfully. Include integration tests and dependent packages when a shared API changes.
- For a banned call, use Clippy's `disallowed-methods`, set a lint level that CI enforces and name the approved replacement. Scope any exception to the owner. Test a rejected example and an allowed one.
- For forbidden dependencies, check declared edges with `cargo metadata`. Inspect the resolved graph with `cargo metadata --format-version 1 --filter-platform <triple>` for each shipped target and feature set. Distinguish development, build and runtime dependencies. A duplicate version is a reason to investigate.
- For a recurring performance regression, keep a fixed input and an independent output check. Use [cpu-perf](../../cpu-perf/SKILL.md) to establish normal variation before setting a time limit. Keep noisy measurements advisory.
