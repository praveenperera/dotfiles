# CLI and styles

When initializing projects, adding components, or writing code - always choose Base UI.
Do NOT use `asChild`, `@radix-ui/*` imports, `data-state`, or `--radix-*` CSS variables.

Base UI (MUI team, v1.0 Dec 2025) ships as a single `@base-ui/react` package.
Full shadcn/ui Base UI docs shipped Jan 2026, all blocks for both libraries Feb 2026.

## CLI Quick Reference

## CLI Quick Reference

```bash
# new project - select a Base UI style (base-vega, base-nova, etc.)
npx shadcn create

# existing project - initialize with Base UI
npx shadcn@latest init

# add components (uses Base UI if components.json style is base-*)
npx shadcn add button dialog select
npx shadcn add --all

# browse available components
npx shadcn list
npx shadcn search [query]

# migrate existing Radix project to Base UI
npx shadcn@latest migrate radix

# add RTL support
npx shadcn@latest migrate rtl

# change icon library
npx shadcn@latest migrate icons
```

### Ensuring Base UI in `components.json`

The `style` field in `components.json` controls which primitive library is used.
**Base UI styles start with `base-`**. Radix styles do NOT have this prefix.

```jsonc
// Base UI (correct)
{ "style": "base-vega" }

// Radix (legacy - do not use)
{ "style": "new-york" }
```

Available Base UI styles: `base-vega`, `base-nova`, `base-maia`, `base-lyra`, `base-mira`.

If a project has a non-`base-*` style, run `npx shadcn@latest migrate radix` to switch to Base UI,
or manually change the `style` field to a `base-*` value and re-add components.

## Visual Styles

Selected during `npx shadcn create`. Can also be set during `init`.

| Style | Character |
|-------|-----------|
| Vega  | Classic shadcn/ui look |
| Nova  | Compact, reduced spacing |
| Maia  | Soft, rounded, generous spacing |
| Lyra  | Sharp, boxy, monospace-friendly |
| Mira  | Dense interface |

## Documentation

- shadcn/ui docs: https://ui.shadcn.com/docs
- Component docs: https://ui.shadcn.com/docs/components/[name]
- Base UI docs: https://base-ui.com/react/overview
- Blocks: https://ui.shadcn.com/blocks
- CLI docs: https://ui.shadcn.com/docs/cli
- Changelog: https://ui.shadcn.com/docs/changelog
