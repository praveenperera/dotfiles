---
name: embedded-captions
description: "Add captions or subtitles to single-subject talking-head videos with Hyperframes. Use for embedded, cinematic or VFX captions, 炸/特效/酷炫字幕, high-end motion graphics, or a named caption style. Choose by style in CATALOG.md (cream, ink, editorial, keynote, documentary, loud, neon, glitch, chrome, velocity, anchor, ordnance, terminal, neonsign, stardust, stomp, scoreboard, transit, vhs, arcade, dossier, laser, thunder, hologram, biolume, aurora, spectrum, papercut, popup, chalkboard, graffiti, brush, inkwater, ransom, lastpage, nightcity). Default to verbatim anchor captions. Transcribe and matte locally. Split multi-shot footage by shot."
metadata:
  tags: captions, embedded-captions, occlusion, matting, talking-head, rembg-matting, whisper, ffmpeg, cinematic
---

# Embedded captions

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Captions are the only addition: never grade, recolor or cover the footage. Only a Theme's own plate effects are exempt.

1. Run the [decision gate](references/decision-gate.md). Refuse clips with no speech, a garbled transcript, burned-in captions or no clear subject. Split multi-shot footage.
2. Shortlist 2-3 looks from the [catalog](CATALOG.md), recommend one and let the user pick. Never ask about engine modes. In autonomous mode, pick and say why. See [identity selection](references/identity-selection.md). When unsure, choose `anchor`.
3. Follow the [pipeline](references/operational-flow.md): `init`, `scripts/prepare.sh`, author, preview, render.
4. Read `safe-zones.json`, look at a frame of each band you'll use, then author for [Cinematic](references/authoring-cinematic.md) or [Theme](references/authoring-theme.md).
5. Pass [visual QA](references/visual-qa.md) with `scripts/preview-frames.cjs` before paying for a render.

Before authoring, read the [caption model](references/caption-model.md) and [non-negotiables](references/non-negotiables.md). Most words stay on a readable rail; embed only rare peaks. Keep captions verbatim and within 80ms of the transcript, and never keep the face fully covered.

Use the [reading index](references/knowledge-index.md) for typography, layout, motion and failure guides. If something is missing, stop and check [dependencies](references/dependencies.md).
