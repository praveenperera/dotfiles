---
name: hyperframes-core
description: The HyperFrames composition contract - build one renderable project. Use for composition structure, the `data-*` timing attributes, `class="clip"`, tracks, sub-compositions, variables, framework-owned media playback, deterministic-render rules, and validation. Also covers Tailwind projects and the STORYBOARD.md / SCRIPT.md plan formats. Read before writing composition HTML.
---

# HyperFrames core

A composition is HTML whose DOM declares timing in `data-*` attributes. Read [building a composition](references/building.md) before writing any. It holds the non-negotiable rules that `lint`, `validate` and `inspect` do not catch, including:

- A standalone root sits directly in `<body>` with an explicit pixel size. A sub-composition root sits inside `<template>`, with its styles and scripts.
- Register exactly one paused timeline, built synchronously, at `window.__timelines["<id>"]`. The key, root ID and host ID must match exactly.
- No clocks, unseeded randomness, network calls or infinite repeats. Never animate `display` or `visibility`.
- Keep media as direct children of the host root, and IDs unique across the assembled page.
- Put full-screen backgrounds on a child, never on the root.

Read by task:

- Start from the [minimal composition](references/minimal-composition.md).
- Use the [reference index](references/reference-index.md) for attributes, tracks, sub-compositions, variables, media, determinism, storyboards, scripts, briefs, subagents or Tailwind.
- Follow [editing and validation](references/editing-and-validation.md) for existing work and final checks. Render only after the user approves.
