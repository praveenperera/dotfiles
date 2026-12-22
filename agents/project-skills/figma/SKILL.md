---
name: figma
description: Import Figma content into a HyperFrames composition - rendered assets, brand tokens, components, storyboard sections → reconstructed motion (frames read as states, not slides) (REST/CLI), Figma Motion animations (MCP), and shaders (MCP source / native export). Use when the user pastes a figma.com link or asks to bring a Figma design, frame, logo, brand, or animation into a video/composition.
---

# Figma to HyperFrames

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Freeze every asset locally at import. Never leave a Figma URL in a composition, and never emit `repeat: -1`.

1. Before any CLI call, check for `FIGMA_TOKEN` in the shell or project `.env`. If it's missing, walk the user through [credentials](references/auth.md) and wait.
2. Route by request:
   - Layer, logo, image, brand color or token: [assets and tokens](references/assets-and-tokens.md)
   - Frame to editable HTML: [components](references/components.md). Import tokens first when both are wanted.
   - Figma Motion or shaders: [motion and shaders](references/motion-and-shaders.md). This needs the Figma MCP connector, not the token.
   - Section of scene frames: [storyboards](references/storyboards.md). Frames are keyframes, not slides.
3. Tell the user what you are pulling, where it landed, what changed and what comes next.

MCP calls can be limited to 6 a month: use `recursive:true` and cache raw responses. Never copy keyframe numbers by hand, and check motion against Figma's own export with `scripts/verify-motion.mjs`.

Read [capabilities and routing](references/routing.md) for link parsing and which path uses which credential.
