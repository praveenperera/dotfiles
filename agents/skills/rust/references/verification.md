# Rust verification

Start with the failure that matters. Use the project's existing tools, pinned versions and commands. Keep a normal regression test for each real failure. Skip new proof machinery for straightforward glue or risks ordinary tests already cover.

## Choose a check

| Failure | Start with |
| --- | --- |
| Invalid state or transition | Give the owning type control of construction and transitions. Test rejected inputs at the boundary. |
| Parsing or serialization | Generate valid values for round trips and malformed inputs for rejection. Check independent fixtures for errors a matching encoder and decoder could hide. |
| Implementations disagree | Run the same inputs against an independent reference. Compare results, errors and observable side effects. Preserve the smallest disagreement. |
| Concurrent operations interfere | Force the event order in a deterministic simulation. Use TLA+ to explore alternative orders across actors. |
| Arithmetic, offsets or bounded decisions | Use Kani on the production function with explicit bounds. |
| An invariant must hold for arbitrary sizes or steps | Use Verus for Rust code or Lean for a mathematical specification. Identify how the proved statement applies to the executable. |

## Concurrent state machines

Check the supported behavior and the existing model's assumptions first. Distinguish an accepted product limit from a missing transition. Map model actions to production operations, especially where one modeled step spans multiple writes, awaits or restarts. Revisit that mapping when either side changes.

For an in-scope counterexample, replay the shortest failing sequence against the real Rust handlers and store. Control time, delivery order and failures explicitly. Keep a regression that asserts the outcome and records enough input to replay it. If the trace cannot occur in production, correct the model or document the assumption that rules it out.

When adding a model check, run a deliberately broken configuration alongside the passing one. Require the expected invariant violation. A timeout, parse error or unrelated failure must fail the check.

## Debugging, tests and review

Reproduce the failure with the same features and target. Prefer an integration test for visible behavior and a unit test for a private invariant.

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
