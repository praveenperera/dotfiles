---
name: hyperframes-animation
description: "All animation knowledge for HyperFrames - atomic motion rules, multi-phase scene blueprints, scene transitions, broader motion-design techniques, AND the seven runtime adapters (GSAP default, plus Lottie, Three.js, Anime.js, CSS keyframes, Web Animations API, TypeGPU). Use for any motion or animation task: pick 2-4 rules and compose, or load a blueprint, or look up runtime-specific API (e.g. GSAP eases / Lottie player / Three.js mixer). Also covers auditing an existing composition's choreography (animation map) and 24 named text-animation effects. HyperFrames-native: single paused timeline, seek-safe, deterministic."
---

# HyperFrames animation

First read the [non-negotiable rules](../hyperframes-core/references/building.md) in `hyperframes-core`: one paused, seekable, finite and deterministic timeline.

1. Pick 2-4 atomic rules from the [rules index](rules-index.md) and combine them on one paused GSAP timeline. This is the default.
2. Use the [blueprints index](blueprints-index.md) only when a scene needs a multi-phase template.
3. For scene changes, read the [transition overview](transitions/overview.md), then the [catalog](transitions/catalog.md).
4. Never measure the DOM while tweening. Compute positions once at setup.
5. Move things only with `x`, `y`, `scale` and `rotation`, never `width`, `height`, `top` or `left`.

Read by task:

- [Routing](references/routing.md) to choose or look up a runtime (GSAP, Lottie, Three.js, Anime.js, CSS, WAAPI, TypeGPU), text effects or HTML-in-canvas
- [Constraints](references/constraints.md) for the full animation limits
- [Techniques](techniques.md) for broader motion design
- [Animation map](references/animation-map.md) to audit existing choreography

Related skills: `hyperframes-creative` for look and narration, `hyperframes-cli` for checks and rendering.
