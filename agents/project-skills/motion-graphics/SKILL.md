---
name: motion-graphics
description: >
  A short, design-led motion graphic where motion is the message - kinetic
  typography, stat count-up, chart/data-viz hit, logo sting / brand lockup,
  lower-third / callout / social overlay, animated map (highlight regions,
  connect places, zoom to a location), animated tweet / news-article /
  headline, webpage / UI animation (scroll, cursor, callouts), or fusing a
  real image's geometry into a chart. Usually under 10s (up to ~30s), no
  narration or live-action subject; renders to MP4 or transparent overlay.
  Longer / narrated / multi-scene → /general-video. Unclear → /hyperframes.
metadata:
  {
    "tags": "orchestrator, motion-graphics, kinetic-type, data-viz, logo-reveal, lower-thirds, news, tweet, webpage, asset-fusion, short-form, overlay, no-narration",
  }
---

# Motion graphics

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Use this for a short, unnarrated piece where motion is the message. Longer, narrated or multi-scene work goes to `/general-video`. When unsure, read `/hyperframes`.

It runs autonomously: ask at most one question, then go through to render. Work in `videos/<project-name>/`, never the workspace root, and run every command in a `(cd "$PROJECT_DIR" && ...)` subshell.

1. Steps 0-3: [initialize, plan, source and design](references/workflow-plan.md). First decide whether the piece needs a search, then find real assets before designing the shot.
2. Steps 4-6: [build, render and verify](references/workflow-build.md). Reuse catalog blocks before writing anything by hand.

- Skip sourcing when `asset_needs` is empty. If a provider is unavailable, continue without assets and log it.
- Never change a fixed duration during repair.
- Offer a preview only when asked, after rendering.

Read by task:

- [Categories](references/categories.md) to classify the request
- [Overview and resume points](references/workflow-overview.md) for phase owners, artifacts or partial work
- [Maintainer notes](references/maintainers.md) only when changing this skill
