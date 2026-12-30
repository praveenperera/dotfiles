# Rust verification

Reproduce failures on the original target and features with the project's pinned tools. Keep the smallest reproducer as a regression. For recurring bugs, pair it with a nearby passing case that tests the same assumption.

## Choose a check

- **Invalid states** — Restrict construction and transitions to the owning type. Test rejection at the boundary.
- **Parsers and codecs** — Generate round trips and malformed inputs. Include independent fixtures since matching encoder and decoder bugs can cancel out.
- **Multiple implementations** — Compare outputs, errors and side effects against an independent reference on identical inputs.
- **Concurrency** — Force time, delivery order and failures in deterministic simulations. Explore alternative orders with TLA+.
- **Bounded arithmetic and decisions** — Use Kani on the production function.
- **Unsafe memory and FFI** — Use Miri. Review how each caller satisfies the documented safety preconditions.
- **Arbitrary sizes or steps** — Use Verus on Rust code or Lean on a specification. Check loop invariants, trusted functions and caller obligations.

## Models and replay

Respect accepted product limits. Recheck model assumptions when code or specifications change, especially where one atomic action spans writes, awaits or restarts. Test any separate model against production.

Replay the shortest counterexample through real handlers and storage. Save the input and assert the outcome. If production cannot reach the trace, correct the model or document what rules it out.

## Tool details

**Kani** — Gate `#[kani::proof]` harnesses with `cfg(kani)`. Add `'cfg(kani)'` to the existing `unexpected_cfgs.check-cfg` list. Bound symbolic collections and loops, keep unwind checks enabled and verify reachability. Test exact fits, refusal and overflow with independent arithmetic, such as a `u128` sum for a `u64` balance.

`cargo kani -p <package> --harness <name>`

**Miri** — Exercise growth, failure, cancellation and cleanup. If a driver cannot run under Miri, substitute only the driver, retain real heap storage and keep a separate integration test with the driver.

`cargo +<toolchain> miri test -p <package> --lib` or use `--test <target>` for integration tests.

## Verify the check

Run a known-good case and a deliberately broken one. Require the specific violation. Treat missing tests, timeouts, build errors and unrelated failures as failed checks.

Keep optional verifiers in separate CI jobs triggered by changes to code, specs, dependencies or tools. Report the property, implementation or model, tool version, bounds, assumptions, exclusions and result. Distinguish injected faults from real defects.
