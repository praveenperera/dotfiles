# Pass 1: structure

## Pass 1: Structure

Only proceed if Findings First identified structural issues that warrant action.

Spawn an agent focused exclusively on structural refactoring. Do not touch style in this pass. Clarity over brevity - explicit code is often better than overly compact.

### Module splitting
- Use line count as a heuristic, not a trigger - large modules may warrant splitting by concern, but too many tiny files can make code harder to follow
- Split by domain boundary, side-effect boundary, or framework boundary, not by arbitrary buckets like `helpers.ts`
- Keep public entrypoints stable unless the user approved API churn
- Avoid barrel files when they obscure dependency direction, hurt tree-shaking, or create cycles; follow the project's import convention when already established

### Function extraction
- Functions doing multiple things: extract helpers
- Each function should have a single clear responsibility
- Keep parsing, authorization, domain decisions, side effects, and rendering separated when the framework allows it
- Same cohesion warning: too many tiny helpers can hurt readability more than a slightly long function

### Nesting reduction
- Early returns and guard clauses at function start
- Optional chaining and nullish coalescing when they improve clarity, not to hide missing cases
- `await` only where sequencing matters; use `Promise.all` for independent work
- Flatten deeply nested control flow
- Prefer discriminated unions and pattern checks over nested conditionals
- Sometimes an imperative loop is easier to reason about than a complex chained expression - prefer clarity

### Type design
- Make impossible states difficult or impossible - encode logic and system state in discriminated unions, branded types, and precise object shapes when it makes things clearer
- Reduce booleans - use union states and named modes instead
- Prefer `unknown` at trust boundaries and narrow deliberately; avoid `any` unless the project has no safer interop path
- Avoid non-null assertions and broad type assertions; use narrowing, parser functions, or local guards instead
- Prefer cohesive objects/modules/classes with behavior near the data they validate over freestanding utility clusters that pass the same state around
- Use generics to express real relationships between inputs and outputs, not to make call sites clever
- Prefer deriving types from canonical data or schemas when that avoids drift; avoid deriving so much that the important domain concept becomes unreadable
- Prefer `Map`/`Set` for repeated keyed lookups and membership checks when object/array scans obscure intent or cost
- Avoid mutation across distant functions; mutation is fine when local, obvious, and simpler than copying

### Framework boundaries
- Respect the framework's data-flow model. For React/Next/Svelte/Vue/server frameworks, inspect nearby code and official project conventions before moving logic across client/server, render/action, or request/background boundaries
- Do not move side effects into render paths or constructors
- Keep serialization boundaries explicit: URL params, JSON, form data, cookies, headers, server actions, RPC calls, queues, and database rows should be parsed before use
- Do not paper over hydration, cache, or async ordering issues with assertions or delayed effects

### Error handling
- Do not swallow errors or return vague `null`/`undefined` for failure unless that is the project's established API
- Use the project's error type, Result pattern, schema error handling, or exception convention consistently
- Add useful context at async and boundary layers
- Preserve error surfaces for callers unless the user approved a public API change

### Dead code and suppression audit
- Review `@ts-ignore`, `@ts-expect-error`, eslint disables, and unsafe casts - remove if genuinely unnecessary, and prefer restructuring over suppressing
- Review unused exports and compatibility paths - remove if genuinely dead, don't leave deprecated code in place
- Keep test-only helpers out of production paths

### Verify
- Run repo-specific format, lint, typecheck, and relevant test commands discovered during setup
