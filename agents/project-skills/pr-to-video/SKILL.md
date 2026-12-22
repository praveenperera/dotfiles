---
name: pr-to-video
description: "Turn a GitHub pull request (a PR URL, owner/repo#N, or 'this PR' in a checked-out repo) into a code-change explainer video - changelog, feature reveal, fix, or refactor walkthrough built from the diff, commits, and files: the input is a code change, not a website. Not a product promo (/product-launch-video) or a no-PR topic explainer (/faceless-explainer). Unclear → /hyperframes."
---

# PR to video

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Use this for one GitHub pull request. For a whole repo or a multi-PR release, use `/general-video`. When unsure, read `/hyperframes`.

You orchestrate in `videos/<project>/`. Run steps in order and pass each gate. Read the [brief contract](../hyperframes-core/references/brief-contract.md) before Step 0. It defines collaborative and autonomous modes for the user gates at Steps 0, 3 and 6.

| Step | Read | Produces |
| --- | --- | --- |
| 0-2 | [setup, source, design system](references/workflow-setup.md) | `hyperframes.json`, `capture/`, `frame.md` |
| 3-4 | [story, audio, visual design](references/workflow-story.md) | `STORYBOARD.md`, `SCRIPT.md`, `audio_meta.json` |
| 5 | [build frames](references/workflow-build.md), one sub-agent per frame | `compositions/frames/`, `index.html` |
| 6 | [finalize](references/workflow-finalize.md) | `renders/video.mp4` |

- Show `npx hyperframes auth status` word for word before the brief. If signed out, wait for the user's choice. In autonomous mode, note it and continue offline.
- If fetching the PR fails, report the error and stop. Never fabricate PR contents.
- Always use the `claude` preset. Size the video from the diff, inside 30-90s for a single headline change.
- Use `/media-use` for audio, images and logos. Run `--adopt` first.
- If a command fails, show stderr and stop. Fix the cause cheaply, then rerun only that check.
- Render only after `lint`, `validate` and `inspect` pass and the user approves. In autonomous mode, ask only whether to preview first.

Use the [route and reading index](references/workflow-index.md) for formats, scripts and other references.
