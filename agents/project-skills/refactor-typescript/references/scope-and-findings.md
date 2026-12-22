# Scope and findings

## Setup

Read the project's AGENTS.md, CLAUDE.md, package.json, tsconfig files, lint config, formatter config, and nearby code before starting. Follow the project's existing framework and style instead of assuming defaults.

Preserve behavior by default. If a refactor exposes a correctness bug, isolate it, write a reproducing test, and report it to the user - don't fix it in the same pass. Ask the user before major module splits, public API changes, persisted data shape changes, route changes, or broad component rewrites.

Discover repo-specific verification first: check package manager files and scripts, then prefer the project's existing commands for format, lint, typecheck, and tests. Run relevant tests before and after when the scope has behavioral risk.

## Scope

- **Recent changes (default)**: Only refactor recently touched code - could mean uncommitted changes, commits on this branch, or the last day or two of work. Ask the user to confirm scope before starting
- **Full sweep**: When the user explicitly asks to refactor a whole module, package, app, or codebase

Infer from context: bare `/refactor-typescript` or "clean up my changes" = recent. "Refactor this codebase" or "refactor this module" = full sweep. When unsure, ask.

## Findings First

Before any refactoring, produce a findings report. Start skeptical - do not assume a refactor is justified.

- Review the code in scope and list concrete problems: maintainability issues, correctness risks, testing gaps, unclear control flow, weak data modeling, unsafe typing, framework misuse
- Every finding must point to specific code with a concrete reason - not "this file is large" or "this could be cleaner"
- Separate actionable problems from code smells. Code smells alone don't justify a refactor
- If the code is already in good shape, say so explicitly and stop
- Order findings by severity. Only proceed to Pass 1/2 for findings that warrant action
