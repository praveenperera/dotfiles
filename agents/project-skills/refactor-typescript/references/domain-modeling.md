# Data-first domain modeling

### Data-first domain modeling

Before extracting helpers or splitting modules, identify the core domain data, invariants, and state transitions. Within the confirmed scope, refactors should usually improve the shape of the data model before optimizing control flow. Prefer reshaping data types so valid states are natural and invalid states are hard or impossible to construct, rather than spreading validation and branching across functions.

TypeScript types are erased at runtime, so pair precise static types with runtime validation at system boundaries. Parse `unknown` external data into precise internal values before business logic runs, using the project's existing parser/schema library when one exists. Avoid trusting `as`, non-null assertions, or generated API shapes as proof that runtime data is valid.

Look for places where the code is compensating for a weak model: primitive obsession, boolean state, loosely related parameters, duplicated validation, sentinel values, optional fields that only make sense in some states, impossible branches, comments that explain invariants the types do not enforce, or large prop/config objects that allow invalid combinations. Move those facts into types, constructors, parsers, and transition functions so callers must provide valid domain values and invalid combinations are difficult to express.

Refactors should consolidate the current understanding of the problem space. Code often represents several layers of past understanding: old assumptions, newer edge cases, compatibility branches, duplicated checks, and patches added after the model proved incomplete. Do not preserve that drift by adding another bandaid. If the domain model is wrong or split across competing representations, propose the fuller reshape that would make the final model explicit, simpler to follow, and easier to verify. Ask before rewriting public APIs, changing persisted formats, removing compatibility paths, or broadening beyond the requested scope. If a behavior change would make the model much simpler or more correct, explain the tradeoff and ask the user before applying it.

Prefer:
- Branded or opaque types for domain primitives (`UserId`, `EmailAddress`, `Cents`) instead of raw `string`, `number`, or `bigint`
- Value objects with private constructors, factories, or parser functions when construction has invariants
- Discriminated unions with payloads for mutually exclusive states instead of `status` fields plus flags/options
- Exhaustive switches over discriminated unions, with `never` checks when the project uses that pattern
- Aggregate methods, reducers, or transition functions for business state changes, so invariants are checked in one consistency boundary
- Parsing/validation at system boundaries, converting loose external data into precise internal types before business logic runs
- Replacing parallel historical representations with one canonical internal representation
- `readonly`, immutable updates, and stable value shapes when mutation makes state transitions hard to trace
- Typestate-like generics only when the state transition is part of the API protocol and compile-time sequencing is worth the extra type complexity

Refactoring heuristic:
1. Identify the invariant the code keeps re-checking
2. Name the domain concept that owns that invariant
3. Find older assumptions or duplicate representations that conflict with the current understanding
4. Introduce the smallest type, parser, factory, or discriminated union that can carry the proof
5. Parse into that type as early as practical
6. Move behavior and transitions onto the type, aggregate, reducer, or domain service
7. Delete now-redundant checks, flags, impossible branches, unsafe assertions, and comments that merely restate the type
8. Preserve external behavior unless the user explicitly approves a correctness or compatibility change

Avoid turning every rule into type-level machinery. If the state depends on persisted/runtime data or would make ordinary code much harder to read, use a runtime discriminated union plus focused constructors and transition functions.
