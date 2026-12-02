---
name: svg-diagram
description: Generate themed SVG diagrams, OG images, and post figures in ~/code/diagrams. Use when creating or changing programmatic diagrams, social cards, or blog SVGs.
---

# SVG diagrams

Do not invent another maker and do not hand-write post SVGs. Use `~/code/diagrams` (on the Mac mini; it has no git remote). This includes social OG cards.

CLI, DSL, and checks: `~/code/diagrams/README.md`.

Before designing or restyling a figure, read [design.md](references/design.md). It decides the look; the house-style components are building blocks, not the design.

The usual build failure is copy that leaves a card or the canvas. Read [overflow.md](references/overflow.md) first.

After final verification, remove the generated Rust build cache as described in
[build.md](references/build.md).

## Reference files

Read these based on the task:

- **[design.md](references/design.md)** - the target look: one takeaway, type scale, color, spacing, charts
- **[overflow.md](references/overflow.md)** - wrap rules and the overflow gate
- **[build.md](references/build.md)** - render, list, check, and `just check`
- **[figures.md](references/figures.md)** - add or change a `FigureDef`, register it, pick a size
- **[examples.md](references/examples.md)** - copyable figures, registration, and embed
- **[authoring.md](references/authoring.md)** - `El` tree, flex, text, and box style
- **[components.md](references/components.md)** - `shell`, `card`, `kicker`, `body_text`
- **[theming.md](references/theming.md)** - `Palette`, `Variant`, `ArrowColor`
- **[decor.md](references/decor.md)** - connectors, charts, and painter marks
- **[publish.md](references/publish.md)** - output sets, fonts, and the post embed
