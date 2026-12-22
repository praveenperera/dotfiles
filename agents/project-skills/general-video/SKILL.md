---
name: general-video
description: >
  The fallback workflow for authoring or editing any custom HyperFrames composition at any
  length or format - longer / multi-scene pieces, brand and sizzle reels,
  montages, title cards, static loops, freeform builds. Use only when no
  specialized workflow fits the input; routing table at /hyperframes.
metadata: { "tags": "orchestrator, general-video, fallback, freeform, composition-authoring" }
---

# General video

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

This is the fallback. If a specialized workflow fits, use it instead; when unsure, read `/hyperframes`. Build exactly what was asked, and propose extras instead of adding them. For small edits, skip planning.

Before writing any composition HTML, have all four:

1. A visual identity from the project spec, or from both `hyperframes-creative/references/house-style.md` and `video-composition.md`
2. A one-sentence concept
3. A deliberate font pairing from the embed list in `hyperframes-creative/references/typography.md`
4. A foreground and density plan

Then work in order, reading each stage when you reach it:

1. [Discovery and visual identity](references/discovery-and-design.md)
2. [Expansion and plan](references/planning.md), for multi-scene work
3. [Static layout first, then motion](references/layout-before-animation.md)
4. [Build routing](references/build-routing.md), to pick guides by content type
5. [Audio](references/audio.md), only if needed. Resolve media through `/media-use`, running `--adopt` first.
6. [Checks and handoff](references/output-checklist.md). Show the preview only at handoff, and render MP4 only when asked.
