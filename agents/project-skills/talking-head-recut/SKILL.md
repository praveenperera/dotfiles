---
name: talking-head-recut
description: Package an existing talking-head / interview / podcast video with timed, designed GRAPHIC OVERLAY cards - kinetic titles, lower-thirds, data callouts, quotes, side panels, picture-in-picture - synced to the transcript, on a 16:9 / 9:16 / 4:5 canvas of your choice; the clip plays untouched underneath. Trigger on "graphic overlays", "on-screen graphics", "package / dress up my video". Not plain subtitles (/embedded-captions). Unclear → /hyperframes.
---

# Talking head recut

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Layer timed graphic cards over an existing talking-head clip. The clip plays untouched: retiming, recoloring, reframing and audio edits are out of scope. For plain subtitles use `/embedded-captions`. When unsure, read `/hyperframes`.

Work in `videos/<project-name>/`, and read each stage when you reach it:

1. Steps 1-5: [check tools, extract, transcribe and correct](references/source-and-transcript.md)
2. Step 6: [storyboard and card count](references/storyboard.md)
3. Step 7: [confirm ratio, layout, style and count](references/visual-direction.md) in one message before designing. Skip it only in autonomous mode or when defaults are pre-approved. Then set the [render strategy](references/render-strategy.md).
4. Step 8: [write each card's HTML](references/card-html.md). No scripts, external URLs or event handlers.
5. Step 9: [assemble](references/assembly.md), then [animate and check](references/animation-and-qa.md)
6. Steps 10-11: [render and report](references/render-and-report.md)

- Let the transcript drive the cards, with at least 5.
- Keep every card and the composition within the clip's duration.
- Re-encode the source with dense keyframes, or it freezes when seeking.
- Keep cards transparent where the video should show.
- Preview only when asked, after rendering. Keep the work directory.

Choose looks from the [design index](references/DESIGN_INDEX.md).
