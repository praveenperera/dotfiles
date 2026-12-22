---
name: install-anti-slop
description: Install and configure the anti-slop Oxlint plugin in a local TypeScript or JavaScript repository. Use whenever a user asks to add anti-slop lint rules, copy the anti-slop plugin, configure opinionated Oxlint rules, or migrate an existing local anti-slop setup.
---

# Install anti-slop

1. Read the repository's agent instructions, `git status`, package manager and existing Oxlint config. Preserve unrelated work and review any existing anti-slop files before replacing them.
2. From the target repository, run `node <skill-directory>/scripts/install.mjs`. Use `--force` only after backing up and reviewing the existing files.
3. Install the same current version of `oxlint` and `@oxlint/plugins` as development dependencies, using the existing package manager.
4. Merge the plugin, ignores and all rules using [configuration](references/configuration.md). Keep existing entries.
5. Run lint and typecheck, or full `vp check` for Vite+. Report findings in owned source. Fix them only if asked, and never suppress or weaken rules or add unsafe casts to pass.
6. Report the copied path, versions, config changes, checks and remaining findings.

Read [procedure details](references/procedure.md) for destinations, version checks and Vite+. Read [migration](references/migration.md) when replacing an older copy.
