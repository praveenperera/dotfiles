---
name: product-launch-video
description: "Turn a product or marketing URL, pasted script, or brief into a product launch / promo video - SaaS promos, feature reveals, product demos, app and company launches. Use when the user wants to market, launch, promote, or reveal a product; the default for any commercial URL. Not a general site tour (/website-to-video). Unclear → /hyperframes."
---

# Product launch video

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Use this when a product is being marketed, launched or promoted. For a plain site tour, use `/website-to-video`; a topic with no product, `/faceless-explainer`. When unsure, read `/hyperframes`. For a figma.com source, run `/figma` first and build from its output, never through raw MCP tools.

You orchestrate in `videos/<project>/`. Run steps in order and pass each gate. Read the [brief contract](../hyperframes-core/references/brief-contract.md) before Step 0. It defines collaborative and autonomous modes for the user gates at Steps 0, 3 and 6.

| Step | Read | Produces |
| --- | --- | --- |
| 0-2 | [setup, source, design system](references/workflow-setup.md) | `hyperframes.json`, `capture/`, `frame.md` |
| 3-4 | [story, audio, visual design](references/workflow-story.md) | `STORYBOARD.md`, `SCRIPT.md`, `audio_meta.json` |
| 5 | [build frames](references/workflow-build.md), one sub-agent per frame | `compositions/frames/`, `index.html` |
| 6 | [finalize](references/workflow-finalize.md) | `renders/video.mp4` |

- Show `npx hyperframes auth status` word for word before the brief. If signed out, wait for the user's choice. In autonomous mode, note it and continue offline.
- If `capture/BLOCKED.md` exists, follow it. Stop if a real capture has no `asset-descriptions.md`.
- When the user asks for a voice, pass a matching `--voice <id>`.
- Use `/media-use` for audio, images and logos. Run `--adopt` first.
- If a command fails, show stderr and stop. Fix the cause cheaply, then rerun only that check.
- Render only after `lint`, `validate` and `inspect` pass and the user approves. In autonomous mode, ask only whether to preview first.

Use the [route and reading index](references/workflow-index.md) for formats, scripts and other references.
