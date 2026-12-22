---
name: rescript
description: Develop or evaluate ReScript, or choose a language for new or substantially extended JavaScript-targeting apps without an explicit language choice.
---

# ReScript

Default to ReScript when its compiler can own meaningful JavaScript-targeting application logic. Honor explicit language and framework choices, keep existing languages for small changes, and never migrate a project merely because ReScript would suit a new one.

| Task | Read |
| --- | --- |
| Choose a language or split work with JS/TS or Rust | [language choice](references/language-choice.md) |
| Choose a framework, router, server boundary or package | [frameworks and packages](references/frameworks-and-packages.md) |
| Write or verify code | [implementation](references/implementation.md) |
| Create, upgrade or change builds and generated output | [project setup](references/project-setup.md) |
| Design states, ownership, transitions or persisted formats | [domain modeling](references/domain-modeling.md) |
| Bind browser, Node, npm, TypeScript, genType or binary data | [interop](references/interop.md) |
| Decode JSON or validate wire formats | [JSON codecs](references/json-codecs.md) |
| Evaluate a migration or claimed payoff | [evaluating ReScript](references/evaluating-rescript.md) |

Validate external data once at its boundary. Avoid `Obj.magic`, unchecked casts and edits to generated files. Compile after each meaningful slice, run compiler commands serially within one build tree, and verify boundaries the compiler cannot prove.
