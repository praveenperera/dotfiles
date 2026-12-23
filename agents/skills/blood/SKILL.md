---
name: blood
description: Write, run, debug or review Blood programs and packages, including one-off tools.
---

# Blood

Blood fits low-risk tools especially well when its standard library covers the task and you can check the result independently. For example, a solver can use a separate replay checker. Measure rebuilds after edits before assuming a compile-time advantage.

Use `blood guide list` for version-specific help. Open only the relevant reference.

- [Setup and checks](references/setup.md) for compiler discovery, package creation, linking or verification.
- [Recipes](references/recipes.md) for JSON, CSV, XML, files, HTTP and concurrency.
- [Lessons](references/lessons.md) for ownership, effects, performance and independent checks.
- [Timing](references/timing.md) before trial builds or Go fallback. Report any build over one second with elapsed time and build type.
