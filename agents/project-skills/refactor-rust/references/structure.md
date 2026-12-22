# Pass 1: structure

## Pass 1: Structure

Only proceed if Findings First identified structural issues that warrant action.

Spawn an agent focused exclusively on structural refactoring. Do not touch style in this pass. Clarity over brevity - explicit code is often better than overly compact.

### Module splitting
- Use line count as a heuristic, not a trigger - large modules may warrant splitting by concern, but too many tiny files can make code harder to follow
- Use Rust 2018+ layout: `module_name.rs` + `module_name/nested.rs`, never `mod.rs`

### Function extraction
- Functions doing multiple things: extract helpers
- Each function should have a single clear responsibility
- Same cohesion warning: too many tiny helpers can hurt readability more than a slightly long function

### Nesting reduction
- Early returns and guard clauses at function start
- `?` operator instead of match on Result/Option
- Collapse nested if-lets into chains with `&&`
- Flatten deeply nested control flow
- Prefer pattern matching over nested conditionals
- Sometimes an imperative loop is easier to reason about than a complex iterator chain - prefer clarity

### Type design
- Make impossible states impossible - encode logic and system state in the type system when it makes things clearer, so the compiler rejects invalid states rather than relying on runtime checks
- Reduce booleans - use enums and state machines instead
- Prefer structs with methods over freestanding functions
- Methods on structs with state, not passing state as function arguments
- Tuple structs for simple wrappers (e.g., `struct Foo(Arc<Inner>)`)
- Newtypes over primitives for domain concepts (e.g., `UserId(u64)` not `u64`)
- Avoid gratuitous `.clone()` where a borrow works just as well (it's noise), but don't contort ownership to avoid a clone when cloning is the clearest option
- If the project already uses actors (`ractor` or `act_zero` for async; crossbeam channels with small actor structs for sync), `Arc<Mutex<T>>` patterns are likely actor candidates - refactor to match, but consider that some one-off Mutex usage may be intentional. If the project doesn't use actors, mention it once as an option but don't repeat if already discussed

### Error handling
- `.unwrap()` only in tests; `.expect()` sparse in prod, mostly for early error-out
- eyre over anyhow; color_eyre for CLIs; `thiserror` for library code errors
- `.context()` / `.wrap_err()` to add meaning at each error layer

### Dead code and suppression audit
- Review `#[allow(dead_code)]` and unused code - remove if genuinely dead, don't leave deprecated code in place
- Review other `#[allow(...)]` attributes - sometimes needed, but often a smell hiding something that needs a restructure rather than a suppression

### Verify
- Run repo-specific lint and test commands discovered during setup
