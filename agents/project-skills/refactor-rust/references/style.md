# Pass 2: style

## Pass 2: Style

Spawn a separate agent focused on style and conventions. Always runs if Pass 1 ran. May also run independently for style-only cleanup even without structural findings.

### Comments
- Inline comments (`//`): prefer lowercase for ordinary prose, but preserve prescribed capitalization for brands, proper nouns, acronyms, identifiers, and quoted text
- Doc comments (`///`, `//!`): start capitalized
- `SAFETY` blocks: all-caps
- No trailing period on comments
- Only "why" comments, not "what"
- Remove comments that only made sense in context of an agent conversation or that reference code no longer present

### Idiomatic patterns
- Avoid redundant closures: `.map(func)` not `.map(|x| func(x))`
- Named imports (`use foo::{Bar, Baz}`) over wildcards
- serde with derive + serde_json over manual JSON
- Inline variable capture in log macros: `warn!("id={id}")` not `warn!("id={}", id)`
- `#[must_use]` on functions with important return values
- `&str` over `String` in params when ownership not needed; `impl AsRef<Path>` / `impl Into<String>` for flexible params
- Conversion naming: `as_` (borrow), `to_` (expensive), `into_` (consume)
- `matches!()` macro for simple boolean pattern checks
- `derive_more` for common traits: `From`, `Into`, `Deref`, `Display`
- `tracing` for logging; `println!` is fine in CLIs for user-facing output

### Verify
- Run repo-specific fmt, lint, and test commands discovered during setup
