---
name: shadcn-baseui
description: Use for React and Next.js UI, shadcn/ui, Base UI (@base-ui/react), shadcn CLI setup, and components such as Dialog, Select, and Popover.
---

# shadcn/ui with Base UI

Always use Base UI (`@base-ui/react`), never Radix. Do not write `asChild`, `@radix-ui/*` imports, `data-state` or `--radix-*` variables.

- `components.json` must use a `base-*` style. If it doesn't, run `npx shadcn@latest migrate radix`, or set a `base-*` style and re-add components.
- Compose with `render={<Link />}`: an element, not a component.
- Style states with boolean attributes such as `[data-open]`.
- Convert `asChild` yourself when copying code by hand. The CLI does it for you.

Read by task:

- [CLI and styles](references/cli.md) to create, init, add, migrate or find docs
- [Base UI patterns](references/base-ui-patterns.md) to write or fix components
- [Component selection](references/component-selection.md) to match a need to a component
- [Component catalog](references/components.md) for imports and part names
- [Base UI vs Radix](references/base-ui-vs-radix.md) to migrate or compare
