---
name: media-use
description: Resolve, generate, transform, catalog, and reuse media for HyperFrames projects. Use for BGM, SFX, images, icons, official brand logos, voiceover, TTS, captions, transcription, background removal, color grades, LUTs, media cuts or reframes, and cross-project media reuse. Produces frozen local assets or paste-ready blocks plus manifest records while keeping search noise out of context.
---

# media-use

Use this as the one entry point for HyperFrames media. HyperFrames owns playback; this skill finds, generates, transforms, freezes and reuses assets.

1. On a new machine, read [setup](references/setup.md) and run `node <SKILL_DIR>/scripts/resolve.mjs --doctor`.
2. Look for reusable assets, then resolve a new one only if none is a trustworthy match:

   ```bash
   node <SKILL_DIR>/scripts/resolve.mjs --type <type> --intent "<description>" --candidates --project .
   node <SKILL_DIR>/scripts/resolve.mjs --type <type> --intent "<description>" --project .
   ```

3. Use the returned path or block. Register outside files with `--from <file-or-url>`.

- Confirm before any call you start that may cost paid credits.
- Resolve official logos through the logo cascade. Never redraw them.
- Never read a `.cube` body into context.

Read by task:

- [Task index](references/task-index.md) for voice, music, SFX, captions, transcription, grading, cutting or background removal
- [Resolver](references/resolver.md) for types, flags and reuse
- [Resolve workflow](references/resolve-workflow.md) for manifests and `--from`
- [Guardrails and media pass](references/guardrails.md) before reusing assets across projects or suggesting missing media
