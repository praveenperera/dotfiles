# Theming

`build` receives `&Palette` for the theme being rendered (`engine/src/color.rs`). Take colors from it. Never inline a hex in a figure: when a figure needs a color the palette lacks, add a named token or post palette to `color.rs` for both themes. [design.md](design.md) says how to choose colors.

## Post palettes

Post figures for praveenperera.com take their colors from the post's named palette, not from the house tokens below:

```rust
let c = p.post(Post::Warpspec); // &'static PostPalette, already in p's theme
```

| `Post` | Accent (dark) | Backdrop (dark) | Shared with |
|---|---|---|---|
| `Warpspec` | green `#6ee7b7` | `#161d1a` | `warpspec-4600x-og.png` |
| `CudaOxide` | orange `#fb923c` | `#1a1714` | `cuda-oxide-agent-cost-og.png` |
| `Speakrs` | yellow `#ffe45c` | `#18211d` | `speakrs-60x-og.png` |
| `Coldcard` | soft blue `#93c5fd` | navy `#0f1626` | both Coldcard posts, `coldcard-missing153-og-dark.png` |
| `Passkey` | violet `#c4b5fd` | `#16141d` | passkey PRF post |

| Field | Use |
|---|---|
| `c.bg` | canvas backdrop, tinted toward the accent |
| `c.panel` | the one level of panel a figure may use |
| `c.rule` | thin separators and axis lines |
| `c.text` / `c.muted` | primary and secondary copy |
| `c.accent` / `c.second` / `c.third` / `c.neutral` | data series, each a `Series` |
| `c.grid` / `c.glow` | backdrop decor; `page()` uses them |

A `Series` has three strengths: `fill` for bars and marks, `ink` for text in that color (the value at a bar's end), and `wash`, a faint tint for a highlighted panel or chip. Light mode darkens each `ink` until it meets WCAG AA on `bg` and `panel`; a test in `color.rs` holds every text color and ink to 4.5:1 in both themes, so a new post palette must pass it too. `fill` is soft and is not text-safe.

Use the house `p.ok` / `p.warn` / `p.bad` families on a post figure only when the meaning is good, risky or bad.

Connectors take a post ink: `ArrowColor::Post(Post::Warpspec, Ink::Accent)`. `Ink` is `Text`, `Muted`, `Rule`, `Accent`, `Second`, `Third` or `Neutral`.

`contrast(a, b)` returns the WCAG ratio of two flat colors.

## House tokens

The older card-stack and geometric figures use these.

## Tokens

| Token | Use |
|---|---|
| `p.bg` | canvas / chrome backdrop |
| `p.shell_bg` | `shell()` backdrop; differs from `p.bg` in light mode |
| `p.card` | elevated surface |
| `p.stroke` | default border |
| `p.text` | primary copy |
| `p.muted` | secondary copy |
| `p.kicker` | small heading; also the blue variant's foreground |
| `p.ok` / `p.ok_bg` / `p.ok_stroke` | success family |
| `p.warn` / `p.warn_bg` / `p.warn_stroke` | warning family |
| `p.bad` / `p.bad_bg` / `p.bad_stroke` | failure family |
| `p.info` / `p.info_bg` / `p.info_stroke` | info family |
| `p.blue_bg` / `p.blue_stroke` | blue family |
| `p.fill_ok` / `p.fill_bad` / `p.fill_warn` / `p.fill_blue` / `p.fill_purple` | solid fills |
| `p.og` | separate scheme for OG and article figures |

## `Variant`

Names a family for `card()` and other variant-colored marks:

`Card`, `Ok`, `Warn`, `Bad`, `Info`, `Blue`.

```rust
let colors = p.variant_colors(Variant::Warn); // .bg, .border, .fg
let fg = p.variant_fg(Variant::Ok);
```

## `ArrowColor`

Connectors must use one of these, or `marker-end` resolves to nothing:

`Text`, `Muted`, `Ok`, `Bad`, `Warn`, `Info`, or `Post(post, ink)` on a post figure.

## OG scheme

`p.og` is the article / social-card palette: `bg`, `panel`, `card`, `header_text`, `body_text`, `code_text`, `muted_text`, `line`, icon-box tokens, and `pill(Pill::{Default, Secure, Untrusted})`.

Social OG cards are composed against a dark backdrop and ship as one dark PNG. Article figures still render both themes.
