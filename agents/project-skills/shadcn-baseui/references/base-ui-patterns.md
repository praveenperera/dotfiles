# Base UI patterns

## Base UI Core Pattern: `render` Prop

Base UI replaces Radix's `asChild` with a `render` prop for component composition.

**Radix (old):**
```tsx
<Button asChild>
  <a href="/about">About</a>
</Button>
```

**Base UI (new):**
```tsx
<Button render={<a href="/about" />}>
  About
</Button>
```

**Important:** `render` takes a React **element** (`<Link />`) not a **component** (`Link`).
Event handlers merge automatically - no need to forward them manually.

## Import Pattern

All imports use subpath exports from the single `@base-ui/react` package:

```tsx
import { Dialog } from '@base-ui/react/Dialog'
import { Select } from '@base-ui/react/Select'
import { Tooltip } from '@base-ui/react/Tooltip'
```

## Common Gotchas

- `render` takes an element not a component: `render={<Link />}` not `render={Link}`
- Styling states use boolean data attributes: `[data-open]` instead of `data-state="open"`
- CSS variables use `--base-ui-*` prefix instead of `--radix-*`
- Animations use native CSS transitions. Style `[data-open]` / `[data-closed]` / `[data-entering]` / `[data-exiting]` attributes
- The CLI auto-converts `asChild` to `render` prop when installing - manual copy/paste requires manual conversion
- Positioning components (Tooltip, Popover, Select, etc.) support `inline-start` / `inline-end` for RTL
