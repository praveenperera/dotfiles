# Publish

A figure names an `OutputSet`, not a path. Paths live on `OutputSet` in `engine/src/figures.rs`.

| Set | Writes to |
|---|---|
| `Blog` | `~/code/blog-posts/images/posts` |
| `AvenceraCrossPost` | `~/code/avencera/web/static/images/blog`, `~/code/blog-posts/images/posts` |
| `Bip110` | `~/code/bip110/web/public/images` |
| `Messianic` | `~/code/propheciesofjesus/public/og` |
| `Scratch` | repo `_scratch/`, from the crate root, not the working directory |

`--out <dir>` redirects every figure to one directory instead of these.

praveenperera.com serves post images only from `~/code/blog-posts/images/posts`, so every figure and social card for it uses `Blog`. The old `~/code/static_sites` paths are gone from the engine: nothing reads them. Avencera figures that are cross-posted to praveenperera.com, such as the speakrs figures, use `AvenceraCrossPost`.

`just build` writes every registered figure, including ones whose posts exist only on local draft branches, and those land as untracked files in `blog-posts`. When the other figures' posts are not on the branch you are publishing to, build with `--only`.

Do not copy generated files into a directory the set does not name.

## Fonts

Inter (400, italic, 500, 600, 700, 800) and JetBrains Mono (500, 700) are vendored in `engine/fonts/` and embedded at build time. Stick to characters those faces contain. Symbols such as `⊕` and `≈` become missing glyphs.

## Embed in a post

From a year folder such as `2026/`. Full figure plus this snippet: [examples.md](examples.md).

```html
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/posts/my-diagram-dark.svg">
  <img src="../images/posts/my-diagram-light.svg" alt="Short factual description">
</picture>
```

When a figure's visible content changes, update its `alt` to describe the new version.
