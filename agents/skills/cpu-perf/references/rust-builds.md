# Cargo build times

Measure the task the developer repeats. Separate cargo check, a linked development binary, tests and a linked release binary. Record clean builds, unchanged cache hits, a function-body edit and a cross-file change. Confirm the edited program produces the new result.

Use a fresh CARGO_TARGET_DIR for a clean project build. Keep dependency downloads outside timing. Record compiler wrappers, shared caches, target CPU, linker, enabled features and job count. Repeat in balanced order on the same cores. Keep other users' caches intact.

Use `cargo build --timings` to locate expensive crates and build scripts. Check `cargo tree -d` and `cargo tree -e features` before changing dependencies. Measure link time before testing LLD or mold. Preserve debug information needed for diagnostics. For repeated release edits, compare `CARGO_PROFILE_RELEASE_INCREMENTAL=true` against Cargo's default release profile. Measure clean cost and executable speed again when changing LTO, codegen units or incremental settings.
