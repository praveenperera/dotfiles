# Rust projects

## Starting a project

Follow the repository's toolchain, lockfile, features and target rules. For a new project use stable Rust and edition 2024. Start with one package. A thin binary and a library can share that package. Keep code that changes together in modules.

For a new executable on a supported target, use the shared mimalloc default. Check for an existing global allocator first. Leave the choice to the final executable when writing a library. Preserve existing allocator choices.

## Workspaces and builds

Split a crate when it has a clear owner, a useful independent test or a stable boundary below a frequently edited caller. A chain of tiny crates can increase rebuild time. Check which tests, features and dependencies move with the code. A dependency does not inherit the caller's `cfg(test)`.

For a new virtual workspace set `resolver = "3"`. Put profiles and common lints at the workspace root. Members inherit workspace lints with `workspace = true` under `[lints]`. Check that the intended members opt in.

Keep host linker paths, cache wrappers and CPU flags out of portable templates. Preserve target settings such as Android page alignment. Start with Cargo's default profiles. Validate the shipping profile separately when overflow checks, panic behavior or target features matter.

If builds are slow, use [cpu-perf](../../cpu-perf/SKILL.md) and its [Cargo guide](../../cpu-perf/references/rust-builds.md). Time an edit through a validated result. Record both `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` where Cargo separates outputs. Isolate both for a cold trial. Verify the actual linker and backend. Test the affected executable, panic handling and required intrinsics.

## Recurring checks

- Reuse the project's just, Cargo or xtask commands. During edits, select the affected package and test. Check the test name and result. A filter that matches nothing can exit successfully. Include integration tests and dependent packages when a shared API changes.
- For a banned call, use Clippy's `disallowed-methods`, set a lint level that CI enforces and name the approved replacement. Scope any exception to the owner. Test a rejected example and an allowed one.
- For forbidden dependencies, check declared edges with `cargo metadata`. Inspect the resolved graph for transitive dependencies under the shipped targets and features. Distinguish development, build and runtime dependencies. A duplicate version is a reason to investigate.
- For a recurring performance regression, keep a fixed input and an independent output check. Use [cpu-perf](../../cpu-perf/SKILL.md) to establish normal variation before setting a time limit. Keep noisy measurements advisory.
