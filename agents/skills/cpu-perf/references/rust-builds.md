# Cargo build times

Measure the task the developer repeats. Separate cargo check, a linked development binary, tests and a linked release binary. Record clean builds, unchanged cache hits, a function-body edit and a cross-file change. Time the edit through a validated result. Verify the actual linker and backend. Check the edited executable’s output, panic behavior and required intrinsics.

Record the profile Cargo actually used. From Cargo 1.101, `build.profile` and `install.profile` can change the defaults for builds and installs. Use an explicit `--profile` when comparing builds that must use the same profile.

Record Cargo’s target and build directories. For a clean project build, set `CARGO_TARGET_DIR` to a fresh directory. If Cargo stores intermediate files separately, also set `CARGO_BUILD_BUILD_DIR` to a fresh directory. Keep dependency downloads outside timing. Record compiler wrappers, shared caches, target CPU, linker, enabled features and job count. Repeat in balanced order on the same cores. Keep other users' caches intact.

Use `cargo build --timings` to locate expensive crates and build scripts. Check `cargo tree -d` and `cargo tree -e features` before changing dependencies. Measure link time before testing LLD or mold. Preserve debug information needed for diagnostics. For repeated release edits, compare `CARGO_PROFILE_RELEASE_INCREMENTAL=true` against Cargo's default release profile. Measure clean cost and executable speed again when changing LTO, codegen units or incremental settings.

## Cargo workspaces and crate boundaries

A workspace lets you select packages and share build artifacts. The dependencies between crates determine what Cargo can build in parallel and what it must rebuild after an edit.

Use the timing report to find a large crate that delays the build. Try moving stable, expensive code into a library crate that the frequently edited code depends on. For example, if you often change CLI output, keep formatting in the CLI and put the parser in a separate library. A formatting edit can then reuse the compiled parser. Independent libraries can compile in parallel once their dependencies are ready.

Keep code that changes together in one crate. Many small crates add compiler startup costs. A long chain of dependencies limits parallel builds. Changes to a shared crate can force many packages to rebuild.

Compare the same edits before and after the split, including a change to a shared API. Time the usual package command, such as `cargo check -p cli`, and the full workspace build separately. Check clean build times too. Keep the split for build speed only if the repeated task gets measurably faster.
