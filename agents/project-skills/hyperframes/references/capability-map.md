# Capability map

HyperFrames **renders video from HTML** - a composition is an HTML file whose DOM declares timing with `data-*` attributes, whose animation runtime is seekable, and whose media playback is owned by the framework. The full authoring contract lives in `/hyperframes-core`; read it before writing composition HTML.

Below: a **capability map** (the domain skills, loaded on demand) and the **intent router** (pick a workflow for any "make me a…" request - usually a video, but also a navigable deck or a composition port). The split is ownership, not output type: a **workflow owns an end-to-end deliverable** (its own project dir, gated steps, sub-agents, final artifact); a **domain skill is a capability layer** a workflow pulls in mid-flight and never owns the task.

## Capability map - the domain skills

Atomic capabilities you load **on demand** - not full workflows; they never own the end-to-end task. For "make me a…" intent, use the intent router below.

| You want to…                                                                                                                                                             | Skill                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------ |
| **Author / edit an HTML composition** - the `data-*` contract, clips, tracks, sub-compositions, variables                                                                | `/hyperframes-core`      |
| **Animate** - atomic motion, scene blueprints, transitions, runtime adapters (GSAP / Lottie / Three.js / Anime.js / CSS / WAAPI / TypeGPU)                               | `/hyperframes-animation` |
| **Author seek-safe keyframes** - GSAP timelines, CSS keyframes, Anime.js, WAAPI, FLIP, paths, masks, SVG morph/draw, 3D depth, plus `hyperframes keyframes` diagnostics  | `/hyperframes-keyframes` |
| **Creative direction** - `frame.md` / `design.md`, palettes, typography, narration, beat planning, audio-reactive                                                        | `/hyperframes-creative`  |
| **Media** - resolve/generate BGM, SFX, image, icon, brand logo, voice, color grade, LUT; TTS voiceover, transcription, background removal, captions; cross-project reuse | `/media-use`             |
| **CLI dev loop** - init, lint, validate, inspect, preview, render, publish, doctor                                                                                       | `/hyperframes-cli`       |
| **Install registry blocks / components** (`hyperframes add`)                                                                                                             | `/hyperframes-registry`  |
| **Import Figma content** - assets, tokens, components, storyboards→reconstructed motion (REST/CLI); Motion (MCP), shaders (MCP source / native export)                   | `/figma`                 |
