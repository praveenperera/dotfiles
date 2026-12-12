# Components

The functions in `engine/src/components.rs` are building blocks. [design.md](design.md) decides the look. Add a component to `components.rs` when several figures need the same new pattern, rather than re-deciding it per figure.

There are two kits. Post figures for praveenperera.com use the post kit, colored from a post palette ([theming.md](theming.md)). The house-style `shell` / `card` / `kicker` kit is what the older figures use; do not mix the two in one figure.

## Post kit

```rust
let c = p.post(Post::Warpspec);
page(c, Backdrop::Glow, [
    Takeaway::number("4,600×").claim("faster than TLC").eyebrow("PaxosCommit, RM = 3").el(c),
    rows,
    footnote(c, "1,357,590,081 distinct states"),
])
.decor(|rects, painter| { /* connectors, if any */ })
```

### `page(c, backdrop, children) -> Fig`

The canvas of a post figure: `c.bg`, padding 72×64, children stacked in a column 48px apart. Returns a `Fig`, so chain `.decor()` on it.

| `Backdrop` | Paints |
|---|---|
| `Plain` | the tinted backdrop alone |
| `Grid` | a 40px grid at 4% opacity |
| `Glow` | the grid plus an accent glow (7.5% at its center) in a 980px-wide box on the left; for a post's lead figure, and only on canvases at least that wide |

The decor is declared as figure-level defs (`Fig::defs`), so it paints under the content.

### `Takeaway`

The one point a figure makes, in Inter ExtraBold with tight tracking and leading.

| Builder | Sets |
|---|---|
| `Takeaway::number("4,600×")` | the number at 128px in `c.accent.ink`, tracking -0.04em |
| `.claim("faster than TLC")` | the line under the number at 44px in `c.text` |
| `Takeaway::headline("One Rust file, CPU and GPU")` | a claim alone at 64px in `c.text`, tracking -0.022em |
| `.eyebrow("…")` | a 22px semibold muted line above |
| `.subtitle("…")` | one 20px muted line below |
| `.size(n)` | override the number's or headline's size |
| `.el(c)` | build the column |

### Atoms

| Function | Look |
|---|---|
| `label(c, text)` | section label, 22px bold `c.text` |
| `note(c, text)` | secondary copy, 17px `c.muted` |
| `value(text, color)` | 22px JetBrains Mono Bold; pass a series `ink` |
| `footnote(c, text)` | 15px mono `c.muted`, for method and sample size |
| `tag(c, text)` | small mono chip on `c.accent.fill` |
| `rule(c)` | 1px separator that stretches across its parent |
| `panel(c, children)` | borderless `c.panel` column, radius 18; at most one level |
| `bar(fill, length, thickness)` | a filled bar for tree-built bar rows |

Display text can also be set by hand: `txt(..).weight(800).tracking(-0.5).leading(1.02)`. `.leading(n)` sets the line box to `n` times the size instead of the house 1.3. `.mono().bold()` is JetBrains Mono Bold; `.bold().mono()` stays Medium.

Worked figures: `engine/src/figures/warpspec_wave/speedup.rs` (bars) and `architecture.rs` (flow with connectors).

## House kit

The older figures use these. A post figure being restyled moves to the post kit.

## `shell(p, title, sub, content)`

Full-canvas frame: title, subtitle, then the figure's content.

- Title is 34px bold `p.text`. Subtitle is 18px `p.muted`, 8px below the title.
- Content sits 24px below the subtitle and grows to fill the remaining height.
- Padding is 40px horizontal, 32px vertical.
- Backdrop is `p.shell_bg`, which is not the same token as `p.bg` in light mode.

If `content` has no grow of its own, `shell` gives it `.grow(1.0)`.

## `card(p, variant, children)`

Rounded panel in a variant's colors. A column.

- Radius 16, border 2, padding 20×16.
- Fill and border come from `p.variant_colors(variant)`.

## `kicker(p, text)`

Small tracked label. Returns the text node itself, so a figure can recolor it:

```rust
kicker(p, "CONFIRMED").color(p.variant_fg(variant))
```

14px, bold, tracking 0.4, default color `p.kicker`.

## `body_text(p, text)`

Muted body copy at 16px. Default item style inside a card.

## Typical card stack

```rust
let body = row([
    card(p, Variant::Card, [kicker(p, "First"), body_text(p, "Some copy")]),
    card(p, Variant::Ok, [kicker(p, "Second"), body_text(p, "More copy")]),
])
.gap(24.0);

Fig::tree(shell(p, TITLE, SUB, col([body])))
```

Worked figures: [examples.md](examples.md).
