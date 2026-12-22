# Pass 2: style

## Pass 2: Style

Spawn a separate agent focused on style and conventions. Always runs if Pass 1 ran. May also run independently for style-only cleanup even without structural findings.

### Comments
- Inline comments (`//`, `{/* */}`): start lowercase
- Doc comments (`/** */`): start capitalized
- No trailing period on comments
- Only "why" comments, not "what"
- Remove comments that only made sense in context of an agent conversation or that reference code no longer present

### Idiomatic patterns
- Named imports over wildcard namespace imports unless the namespace carries meaning
- Avoid redundant closures: `.map(parseUser)` not `.map((value) => parseUser(value))`
- Prefer `const` over `let`; use `let` only when reassignment is meaningful
- Prefer `??` over `||` for defaulting nullable values
- Prefer `for...of` or a clear loop when chained array methods hide control flow, allocation, or early exits
- Prefer object rest/destructuring when it makes ownership and remaining props clear
- Avoid broad `Record<string, unknown>` shapes once keys are known
- Avoid spreading unvalidated external data into domain objects, props, database writes, or API responses
- Use the project's formatter and import sorter rather than hand-formatting
- Keep test names behavioral; avoid tests that only restate implementation details

### Verify
- Run repo-specific format, lint, typecheck, and relevant test commands discovered during setup
