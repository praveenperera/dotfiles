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
