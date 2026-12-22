---
name: hyperframes-registry
description: Discover, install, wire, and contribute HyperFrames registry blocks and components. Use for hyperframes catalog or add, tag-based installs, hyperframes.json paths, block sub-composition wiring, component snippet merging, registry manifests, demos, templates, and upstream registry contributions.
---

# HyperFrames registry

Use registry items instead of rebuilding common effects. **Blocks** are standalone sub-compositions, mounted with `data-composition-src`. **Components** are snippets merged into a host composition.

1. Find an item: `npx hyperframes catalog --json`. Don't rely on a static list.
2. Install it: `npx hyperframes add <name-or-tag>`. A tag installs every match.
3. Read the installed file and the printed snippet, then wire it: [block](references/wiring-blocks.md) or [component](references/wiring-components.md). A block's host ID must match its internal ID.
4. Run `lint`, `check` and `preview`.

Read by task:

- [Usage](references/usage.md) for command examples, default paths and wiring rules
- [Discovery](references/discovery.md) to choose items or inspect manifests
- [Install locations](references/install-locations.md) to change paths in `hyperframes.json`
- Examples: [add a block](examples/add-block.md), [add a component](examples/add-component.md)
- [Templates](references/templates.md) to start from a registry example
- [Contributing](references/contributing.md) and [component demos](references/demo-html-pattern.md) for upstream items
