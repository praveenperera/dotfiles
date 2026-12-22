# Route, orchestration and reading index

Use this skill to turn a body of text into an explainer video: pick a design system, plan a teaching story, and build it frame by frame in HyperFrames. **Faceless** means every visual is invented downstream - there is no capture step and no real asset inventory.

> **Confirm the route before Step 0.** You are the orchestrator. Run each step, verify its gate, and only then continue. This skill is for **explaining a topic from text, with no product and no website to capture**. Route other intents elsewhere: a product launch/promo → `/product-launch-video`; a tour of a real site → `/website-to-video`; a GitHub PR → `/pr-to-video`; captions on existing footage → `/embedded-captions`; a short unnarrated motion graphic → `/motion-graphics`. If the user says only "make a video" or the route is uncertain, read `/hyperframes` first.

You are the orchestrator. Work in `videos/<project>/`. Run steps in order and pass each gate before continuing. User-gated steps are Step 0, Step 3, and Step 6. Read `../../hyperframes-core/references/brief-contract.md` before Step 0 - it defines the two modes, the gate types, and the brief fields; the mode governs the Step 0/3/6 gates. Do every step yourself except Step 5, where you dispatch one sub-agent per frame. Do not put design or motion rules here; those live in the frame-worker sub-agent, this skill's local `../../hyperframes-animation/rules/` + `../../hyperframes-animation/blueprints/`, and `hyperframes-creative`.

Workflow: Step 0 setup → `hyperframes.json`; Step 1 brief → `capture/extracted/`; Step 2 design system → `frame.md`; Step 3 storyboard/script → `STORYBOARD.md` and `SCRIPT.md`; Step 3.1 audio → `audio_meta.json`; Step 4 visual design → enriched `STORYBOARD.md`; Step 5 frames → `compositions/frames/NN-*.html` and `index.html`; Step 6 final render → `renders/video.mp4`.

## Quick Reference

**Formats:** landscape `1920x1080`; portrait `1080x1920`; square `1080x1080` - derived from the destination (brief contract § 2). Set the format once in the storyboard frontmatter.

**Faceless deltas vs a captured-asset workflow:** no Step 1 capture (synthetic `tokens.json` + `visible-text.txt`); no `asset-descriptions.md` and no `capture/assets/`; no asset-staging in Step 4; `asset_candidates` empty by default; every visual is invented by the Step 5 workers (typography / abstract graphics / diagrams / data-viz). A user-supplied `public/<basename>` image is the only real asset path.

**Background scripts:** the workflow ships only these under `scripts/`: `build-frame` for adopting + brand-remixing a frame preset into `frame.md` (+ caption skin); `audio` for TTS, transcription, BGM, SFX, and duration syncing; `captions`; `transitions` for inject and verify; and `assemble-index`. Everything else is the `hyperframes` CLI.

The reusable, domain-agnostic shot shapes live in `../../hyperframes-animation/blueprints/` (indexed by `../../hyperframes-animation/blueprints-index.md`).

| Read                                                                                                                                                        | When                                                                           |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| [../../hyperframes-core/references/brief-contract.md](../../hyperframes-core/references/brief-contract.md)                                                      | Step 0: the interaction mode, brief fields, and how to ask.                    |
| [../../hyperframes-creative/references/story-spine.md](../../hyperframes-creative/references/story-spine.md)                                                    | Step 3: story doctrine - hook language, value-before-evidence, proposal shape. |
| [../../hyperframes-creative/frame-presets/](../../hyperframes-creative/frame-presets/)                                                                          | Step 2: choose and adopt a frame preset.                                       |
| [../../hyperframes-creative/references/design-spec.md](../../hyperframes-creative/references/design-spec.md)                                                    | Step 2: apply brand tokens correctly.                                          |
| [story-design.md](story-design.md)                                                                                                  | Step 3: plan the explainer story.                                              |
| [../../hyperframes-animation/blueprints-index.md](../../hyperframes-animation/blueprints-index.md)                                                              | Step 3: role→blueprint menu. Step 4: pick the shot shape.                      |
| [../../hyperframes-core/references/storyboard-format.md](../../hyperframes-core/references/storyboard-format.md)                                                | Step 3: write `STORYBOARD.md`.                                                 |
| [../../hyperframes-core/references/script-format.md](../../hyperframes-core/references/script-format.md)                                                        | Step 3: write `SCRIPT.md`.                                                     |
| [../../media-use/audio/references/tts.md](../../media-use/audio/references/tts.md)                                                                              | Step 3.1: choose or understand TTS providers and voices.                       |
| [visual-design.md](visual-design.md)                                                                                                | Step 4: write the frame's shot sequence (+ Layout vocabulary).                 |
| [motion-language.md](motion-language.md)                                                                                            | Step 4: the motion vocabulary + the motion doctrine.                           |
| [cut-catalog.md](cut-catalog.md)                                                                                                    | Step 4-5: the cut catalog (worker builds within-frame seams).                  |
| [../../hyperframes-animation/rules-index.md](../../hyperframes-animation/rules-index.md) + [../../hyperframes-animation/rules/](../../hyperframes-animation/rules/) | Step 5: local rule recipe bodies for the cited motions.                        |
| [../sub-agents/frame-worker.md](../sub-agents/frame-worker.md)                                                                                                  | Step 5: dispatch per-frame workers.                                            |
| [../../hyperframes-core/references/subagent-dispatch.md](../../hyperframes-core/references/subagent-dispatch.md)                                                | Step 5: dispatch sub-agents safely.                                            |
