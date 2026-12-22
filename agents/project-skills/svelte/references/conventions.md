# Quick reference and conventions

## Quick Reference

| Need | Use |
|---|---|
| Local component state | `$state` |
| Computed from other state | `$derived` / `$derived.by()` |
| Side effects, data fetching | `$effect` |
| Component props | `$props()` with `interface Props` |
| Two-way binding (sparingly) | `$bindable` |
| Global state across pages | Class-based rune store (`.svelte.ts`) |
| Shareable/bookmarkable state | URL params via `$app/state` |
| Debounced input | `Debounced` from runed |
| Persistent preferences | `PersistedState` from runed |
| Click outside detection | `onClickOutside` from runed |
| Reactive async data | `resource` from runed |
| Explicit watch with deps | `watch` from runed |
| Schema-validated URL params | `useSearchParams` from runed |

## Key Conventions

- **Callback props over `$bindable`**: Use `onchange`, `onsubmit` for child-to-parent communication. Reserve `$bindable` for form inputs where two-way binding genuinely simplifies code
- **Class-based stores**: Prefer class with `$state` fields over function-based (V8 optimizes classes). File must be `.svelte.ts`
- **URL state**: Shareable data (search query, filters, pagination) in URL params. Local-only data (loading, dropdowns) in `$state`
- **Icons**: `@lucide/svelte` - import from `@lucide/svelte/icons/icon-name`
- **Styling**: `cn()` helper (clsx + tailwind-merge) for class merging. Semantic color tokens (`bg-background`, `text-foreground`, `bg-primary`)
- **Variants**: `tailwind-variants` (`tv()`) for component variant definitions
- **Headless UI**: `bits-ui` for accessible components (Command, Dialog, etc.)
- **Children**: `{@render children?.()}` not `<slot />`
- **Event syntax**: `onclick={handler}` not `on:click`
- **Check runed first**: Before writing custom utilities for debouncing, persistence, element tracking, click-outside, etc., check if runed already provides it
