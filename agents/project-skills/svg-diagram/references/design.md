# Design

How a figure should look. This decides the look of every article figure and social card. The house-style components in [components.md](components.md) are building blocks, not the design: when they conflict with this page, this page wins.

The reference look is the social cards: `~/code/blog-posts/images/posts/warpspec-4600x-og.png`, `cuda-oxide-agent-cost-og.png` and `speakrs-60x-og.png`. Open them before restyling a figure. A post figure carries more information than a card, but it should read as the same family.

## One takeaway

- Every figure makes one point. Lead with it: a large number or a claim of at most about eight words, not a sentence-long title.
- A subtitle is optional and at most one short line. Method, caveats and sample sizes go in the post's prose or in one small monospace footnote.
- If a figure needs two takeaways, it is two figures, or one of them belongs in the prose.

## Hierarchy through type

- Use a wide type scale. The takeaway is the largest thing on the canvas, often 64 to 160px in Inter ExtraBold with tight tracking (about -0.03 to -0.05 em). Section labels are 18 to 24px bold. Secondary copy is 15 to 17px in the muted color.
- Set numbers, units and code in JetBrains Mono Bold: values at bar ends, byte counts, instruction counts, identifiers.
- Avoid a canvas where every piece of text is between 15 and 36px. That is what makes a figure read as a dashboard.

## Less text

- Labels are a few words. No paragraphs inside cards, and at most two short lines per item.
- If a figure needs a sentence to be understood, write that sentence in the post next to it.
- Prefer direct labels on the data to a separate legend.

## Color

- Each post gets one accent color, shared by its figures and its social card. Use named post palettes in `engine/src/color.rs`, never hex in a figure.
- Backgrounds are tinted toward the accent: a near-black with a hint of the hue in dark mode, a near-white in light mode. Not stock slate.
- Data uses soft versions of the accent and one or two quiet neutrals. Avoid saturated stock blue (`#2563eb`) and flat gray bars.
- Use the semantic families (`Ok`, `Warn`, `Bad`) only when the meaning is good, risky or bad, not as decoration.
- Light mode is the same design, not an afterthought: darken the accent until text on the background meets WCAG AA (4.5:1 for body text).

## Space, not boxes

- No card inside a card. At most one level of panel, and only when grouping is the point.
- Separate groups with whitespace, alignment and thin rules. Every border adds noise.
- Generous margins. Leave empty canvas rather than filling it.

## Charts

- Linear scales unless the axis says otherwise. A bar too small to see gets a fixed minimum width, and the value label makes the size clear.
- Put the value at the end of each bar, in mono, in the bar's color.
- Order bars so the comparison reads in one direction, usually largest to smallest or baseline first.

## Decor

- A faint 40px grid and a soft radial glow of the accent suit social cards and a post's lead figure. Keep body figures quieter.
- Decor never competes with the data: grid lines at about 3 to 4% opacity, glow at about 7 to 8%.

## Accuracy

- Restyling never changes a number, a label's meaning, or a claim. Every number must match the post text it sits next to.
- Keep the SVG `<title>` and `<desc>` accurate, and update the post's `alt` text if the visible content changes.

## Engine support

When the engine lacks a font weight, color token, component or decor this page asks for, add it to the engine (`engine/fonts/`, `engine/src/color.rs`, `engine/src/components.rs`, `engine/src/chart.rs`) and document it in [theming.md](theming.md) or [components.md](components.md). Do not fake it per figure.
