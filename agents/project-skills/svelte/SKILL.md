---
name: svelte
description: Build or review Svelte 5 and SvelteKit pages, layouts, reactive stores, and component libraries. Use for .svelte or .svelte.ts files, runes ($state, $derived, $effect, $props, $bindable), or runed utilities (Debounced, PersistedState, onClickOutside, watch, resource).
---

# Svelte 5 and SvelteKit

Stack: SvelteKit 2, Svelte 5 runes, TypeScript and Tailwind CSS.

- Use `onclick={handler}` and `{@render children?.()}`, not `on:click` or `<slot />`.
- Compute with `$derived`. Keep `$effect` for side effects.
- Prefer callback props over `$bindable`, except for form inputs.
- Put shared state in class-based `.svelte.ts` stores and shareable state in URL params.
- Check `runed` before writing a custom reactive utility.

Read by task:

- [Quick reference and conventions](references/conventions.md): what to use for each need, icons, styling, variants, headless UI
- [Runes](references/svelte5-runes.md): state, derived values, effects, props, stores
- [Runed utilities](references/runed-utilities.md): debounce, persistence, observers, keyboard and more
- [Component patterns](references/component-patterns.md): creating or changing components
- [Gotchas](references/gotchas.md): effect loops, SSR and race conditions
