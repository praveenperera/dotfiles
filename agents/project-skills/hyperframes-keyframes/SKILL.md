---
name: hyperframes-keyframes
description: Use when a HyperFrames composition needs seek-safe 2D or 3D keyframes, GSAP timelines, CSS keyframes, Anime.js, WAAPI, FLIP, paths, masks, SVG morph or draw, text trails, 3D depth, or `hyperframes keyframes` diagnostics. Do not use for broad scene strategy, brand design, media sourcing, captions, or general video planning.
---

# HyperFrames keyframes

Treat keyframes as a pose contract: visible states, one continuous subject, a seek-safe runtime and verified pixels. Use `hyperframes-animation` for broad scene recipes and `hyperframes-cli` for full command help.

1. Name the moving subject, the poses that prove the motion, the final state and the runtime.
2. Choose the smallest mechanism that works. If that's unclear, read [mechanisms](references/keyframe-patterns.md).
3. Read the [authoring contract](references/authoring.md). Build synchronously, register the runtime, and keep every duration and loop finite.
4. Follow [verification](references/verification.md): lint, validate, `hyperframes keyframes`, one focused `--shot`, then snapshots at proof times. Fix the source and rerun only the failing check until the pixels prove the motion.

- Never drive motion with clocks, timers, unseeded randomness, or hover or scroll triggers.
- Preserve the starter layout, copy, assets, colors and final state unless asked to redesign.
- The final frame is part of the animation. Don't reset or end on black unless asked.

Read the [core contract and completion gate](references/contract-and-gate.md) before calling the work done.
