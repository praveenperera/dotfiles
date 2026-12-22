---
name: faceless-explainer
description: "Turn arbitrary text - an article, notes, a topic, a brief - into a faceless explainer video: there is no site or footage to capture, so the visuals are invented per scene (typography, abstract graphics, diagrams, data-viz). Use for topic explainers, concept breakdowns, how-tos, listicles. Not a product promo (/product-launch-video) or a site tour (/website-to-video). Unclear → /hyperframes."
---

# Faceless explainer

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Use this to explain a topic from text, with no product and no website. For a product, use `/product-launch-video`; a site, `/website-to-video`; a PR, `/pr-to-video`. When unsure, read `/hyperframes`.

You orchestrate in `videos/<project>/`. Run steps in order and pass each gate. Read the [brief contract](../hyperframes-core/references/brief-contract.md) before Step 0. It defines collaborative and autonomous modes for the user gates at Steps 0, 3 and 6.

| Step | Read | Produces |
| --- | --- | --- |
| 0-2 | [setup, source, design system](references/workflow-setup.md) | `hyperframes.json`, `capture/`, `frame.md` |
| 3-4 | [story, audio, visual design](references/workflow-story.md) | `STORYBOARD.md`, `SCRIPT.md`, `audio_meta.json` |
| 5 | [build frames](references/workflow-build.md), one sub-agent per frame | `compositions/frames/`, `index.html` |
| 6 | [finalize](references/workflow-finalize.md) | `renders/video.mp4` |

- Show `npx hyperframes auth status` word for word before the brief. If signed out, wait for the user's choice. In autonomous mode, note it and continue offline.
- Do not run `capture`. Save the user's text word for word, and invent every visual. The only real asset is an image the user supplies.
- Use `/media-use` for audio, images and logos. Run `--adopt` first.
- If a command fails, show stderr and stop. Fix the cause cheaply, then rerun only that check.
- Render only after `lint`, `validate` and `inspect` pass and the user approves. In autonomous mode, ask only whether to preview first.

Use the [route and reading index](references/workflow-index.md) for formats, scripts and other references.
