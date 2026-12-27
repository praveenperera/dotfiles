# Rust verification

Start with the failure that matters. Use the project's existing tools, pinned versions and commands. Keep a normal regression test for each real failure. Skip new proof machinery for straightforward glue or risks ordinary tests already cover.

## Debugging, tests and review

Reproduce the failure with the same features and target. Prefer an integration test for visible behavior and a unit test for a private invariant. For parsers, try property tests or fuzzing. For concurrency, force the failing order without sleeps.

When a decision rule fails twice, test the underlying assumption with a failing example and a nearby passing example before changing the rule again. Keep both as regression tests. Compare outcomes, warnings and missing evidence across revisions. Check model assumptions independently of proofs about the code.

Review public API compatibility and error paths. At each unsafe operation, check that the `SAFETY` comment explains how the caller meets every precondition.

## Kani for bounded decisions

Use Kani for arithmetic, offsets, limits and state transitions where a missed case has a high cost. Separate the decision from storage or I/O. Call the same function from production and a `#[kani::proof]` harness behind `cfg(kani)`. Register it under `[lints.rust]` (or inherited `[workspace.lints.rust]`) so strict Clippy accepts it. Preserve other registered names and the existing lint level.

```toml
unexpected_cfgs = { level = "warn", check-cfg = ['cfg(kani)'] }
```

Choose symbolic inputs. Bound loops and collection sizes explicitly. Keep unwind checks enabled. Cover success, refusal, exact fits and overflow. Make the expected result independent. For example, compare a payment plus its fee in `u128` against a `u64` balance. A saturating sum in both the check and the application can hide a one-unit shortfall.

Run `cargo kani -p <package> --harness <name>` after project setup. Check the named harness, assumptions and reachability. Add `--coverage` when you need a coverage report. Replay a counterexample in a normal test.

## Miri for unsafe host memory

Use Miri when changing unsafe Rust, allocation, initialization, aliasing, FFI buffers or destruction. Check `rustup toolchain list` for the project pin or an installed nightly with Miri. Use `cargo +<toolchain> miri test -p <package> --lib` for library unit tests or replace `--lib` with `--test <target>` for integration tests.

Exercise the real ownership code through growth, failure, cancellation and cleanup. If a foreign driver cannot run under Miri, use real heap storage and replace only the driver. Keep the integration test with the real driver. List skipped paths and substitutions. Miri checks the executions it observes.

## Verus for invariants

Use Verus for properties such as nonoverlapping ranges, valid indices or conservation of a total across an arbitrary number of steps. State the preconditions and postconditions. Maintain a loop invariant that connects each step to the result. Prefer a shared executable body with proof annotations.

Run the project's verifier and check the expected functions. Review assumptions, trusted functions and caller obligations. If the proof uses a copied loop or replaces a container, identify the model and test its agreement with production. Limit the claim to what the proof covers.

## Keeping ordinary builds light

Keep optional toolchains in separate commands and CI jobs. Include changes to checked code, specifications, dependencies and tool versions in the triggers. When adding a check, try an incorrect example and confirm it fails for the intended reason. Missing tests, build failures and timeouts do not demonstrate detection.

Report the property, production or model path, tool version, bounds, assumptions, exclusions and result. Separate real defects from deliberately injected faults.
