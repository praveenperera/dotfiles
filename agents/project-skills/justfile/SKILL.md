---
name: justfile
description: Create, edit, explain, or debug justfiles, recipes, variables, settings, attributes, and modules. Use when the user mentions just or justfile, or asks how to run project commands.
---

# Justfile

Read the existing `justfile` and match its style. Run `just -l` to list recipes, `just <recipe> [args]` to run one, and `just -n <recipe>` to preview it before running anything destructive.

- Indent recipe bodies with 4 spaces or 1 tab.
- Each line runs in its own shell. Use a shebang or `[script('bash')]` recipe with `set -euo pipefail` for multi-line logic.
- Quote interpolated values with `quote(...)` when they may contain spaces or shell characters.
- Put `[confirm("...")]` on destructive recipes.

Read by task:

- [Syntax](references/syntax.md): parameters, dependencies, variables, settings, attributes, conditionals, strings
- [Functions, modules and imports](references/functions-and-modules.md)
- [Structure and patterns](references/patterns.md): groups, default list, CI, cross-platform recipes
- [Running just](references/running.md): command-line forms
