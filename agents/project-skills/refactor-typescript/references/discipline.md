# Refactoring discipline

## Refactoring Discipline

- When refactoring code that calls external packages, read the package docs or source to verify behavior - use `/btx`, generated docs, local `node_modules`, or official docs as appropriate
- When code has documented assumptions, trace the data flow backwards to verify callers satisfy them
- Refactoring is an opportunity to catch correctness bugs - question the logic, not just the structure
- Avoid bandaid refactors that preserve a known-wrong model. Churn is acceptable only inside confirmed scope, with preserved external behavior, when it consolidates the domain model, removes competing representations, and leaves the code simpler, more correct, and easier to trace
