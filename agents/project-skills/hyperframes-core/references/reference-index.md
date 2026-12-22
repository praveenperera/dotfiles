# Reference index

HyperFrames renders video from HTML. A composition is an HTML file whose DOM declares timing with `data-*` attributes, whose animation runtime is seekable, and whose media playback is owned by the framework.

This skill is the **technical contract** - how to build one hyperframes project. [building.md](building.md) is the build guide; per-topic detail is indexed next, read on demand. Other concerns live in the sibling domain skills - `hyperframes-animation`, `hyperframes-creative`, `media-use`, `hyperframes-cli`, `hyperframes-registry`. The [capability map](../../hyperframes/references/capability-map.md) says what each one covers.

## References

| File                                 | Read it to…                                                                                                             |
| ------------------------------------ | ----------------------------------------------------------------------------------------------------------------------- |
| `minimal-composition.md`  | start from the smallest renderable composition skeleton                                                                 |
| `composition-patterns.md` | choose monolithic vs modular; structure a modular `index.html`; pick a sub-comp archetype                               |
| `data-attributes.md`      | look up any `data-*` (root / clip / sub-comp host / variable binding / legacy aliases); use `class="clip"`              |
| `tracks-and-clips.md`     | pick `data-track-index`, handle same-track overlap / z-index, time a clip relative to another                           |
| `sub-compositions.md`     | wire a sub-composition (host attrs, `<template>`, per-instance vars) and animate inside it                              |
| `variables-and-media.md`  | declare and bind variables; place `<video>`/`<audio>`, set volume, trim                                                 |
| `determinism-rules.md`    | build a seekable timeline; determinism bans; the animatable-property allowlist; layout / text fit                       |
| `full-screen-motion.md`   | author full-frame motion with shared backgrounds                                                                        |
| `storyboard-format.md`    | author a `STORYBOARD.md` plan (+ the parsed manifest)                                                                   |
| `brief-contract.md`       | conduct a creation workflow's intake - interaction mode (collaborative / autonomous), shared brief fields, asking rules |
| `script-format.md`        | author the optional `SCRIPT.md` locked narration                                                                        |
| `subagent-dispatch.md`    | map subagent dispatch verbs (parallel fan-out / background / wait) to your harness                                      |
| `tailwind.md`             | work in a Tailwind v4 project (`init --tailwind`; runtime contract differs from Studio's v3)                            |

For animation runtime specifics (GSAP API, Lottie, Three.js, etc.) go to `hyperframes-animation` → `adapters/<runtime>.md`.
