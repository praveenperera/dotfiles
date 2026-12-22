---
name: music-to-video
description: "Turn a music track (an audio file, a video to pull audio from, or a track generated from a mood brief) into a beat-synced video - lyric video, slideshow, or kinetic promo. The music drives all pacing; any user-supplied images/videos are cut onto the same beat grid, and a complete video needs zero assets. Narrated pieces → the input-matched workflow (see /hyperframes). Unclear → /hyperframes."
---

# Music to video

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Use this for a music track with no narration and no site capture. The music drives all pacing. You orchestrate in `videos/<project>/`: run steps in order and pass each gate.

| Step | Read | Produces |
| --- | --- | --- |
| 0-1 | [setup and analysis](references/workflow-setup.md) | `assets/bgm.mp3`, `audiomap.json` |
| 2-3 | [skeleton and plan](references/workflow-plan.md) | `STORYBOARD.md`, `frame.md` |
| 4-5 | [build and assemble](references/workflow-build.md), one sub-agent per frame | `compositions/frames/`, `index.html` |
| 6 | [verify and render](references/workflow-finalize.md) | `renders/video.mp4` |

- Read the [brief contract](../hyperframes-core/references/brief-contract.md) before Step 0. The plan (Step 3) and render (Step 6) need user approval; in autonomous mode, post a summary and proceed, asking only whether to preview first.
- `analyze-beatgrid.py` is the only beat analyzer. Trust its tempo and beats only on truly rhythmic music; pace calm music by phrase.
- Before generating a track, show `npx hyperframes auth status` word for word. If signed out, wait for the user's choice. In autonomous mode, continue offline.
- Never change duration or audio timing to hide a sync problem.

Use the [orchestration and reading index](references/workflow-index.md) to resume partial work or find scripts and catalogs.
