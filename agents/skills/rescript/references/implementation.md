# Implement and verify

## Implementation constraints

- Model states with records, variants, `option`, and `result`; preserve origin, authority,
  lifecycle, and transition information when behavior depends on them. Use exhaustive switches
  over closed variants and validate external data once at its owning boundary
- Let inference remove routine annotations. Use explicit types at public APIs, domain boundaries,
  recursive values, and places where inference would communicate the wrong contract
- Inspect installed exports/types and version compatibility before declaring externals. Bind the
  used surface once behind a typed owner; keep ordinary consumers in ReScript. Use genType for
  TypeScript consumers of ReScript-owned APIs, not duplicate hand-maintained types
- Avoid `Obj.magic`, unchecked casts, dishonest non-null types, unvalidated `JSON.parse` results,
  and edits to generated files
- Reuse project conventions. Do not add a controller or migrate static literals without a useful
  invariant, or create compatibility probes where the project already demonstrates the integration
- Compile after each meaningful slice and fix the first causal type error before downstream errors

## Verify

Run the repository's formatter, ReScript/framework builds, linter, and relevant tests. Run
compiler-related commands serially within one build tree. Stop framework or Worker watchers that
bundle in-source generated files before formatting or clean verification; they can observe files
between replacement steps.

Verify boundaries the compiler cannot prove. The references cover browser hydration and initial
URL state, binary parity or semantic decoding, Worker routes/responses, and legacy/fresh persisted
state. Apply those checks only when the behavior is in scope. Use current official documentation
when syntax or configuration may have changed.

The compiler does not guarantee lower delivery cost, sound external declarations, or domain facts that the model omits.
