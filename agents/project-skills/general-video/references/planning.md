# Prompt expansion and planning

### Step 2 - Prompt expansion → `hyperframes-creative`

Run for every multi-scene composition (skip for single-scene pieces and trivial edits). Ground the request against the design spec + house style into a consistent intermediate that downstream work reads the same way. See `hyperframes-creative/references/prompt-expansion.md`.

### Step 3 - Plan

Before writing HTML, think at a high level:

1. **What** - the viewer experience: narrative arc, key moments, emotional beats. For a narrated story piece, follow `hyperframes-creative/references/story-spine.md` - hook in viewer-outcome language, the message landing by beat 2, evidence after.
2. **Structure** - how many compositions, sub-comp vs inline, which tracks carry video / audio / overlays / captions. For the monolithic-single-file vs modular-sub-comp call, see `hyperframes-core/references/composition-patterns.md` § Two Architectures (rule of thumb: ≥3 hard scene cuts, or any reused scene → modularize; a short single-scene piece stays one file).
3. **Rhythm** - name the pattern before implementing (e.g. `fast-fast-SLOW-SHADER-hold`); see `hyperframes-creative/references/beat-direction.md`.
4. **Timing** - which clips drive duration, where transitions land, the pacing.
5. **Layout** - build the end state first (see [layout-before-animation.md](layout-before-animation.md)).
6. **Animate** - then add motion via `hyperframes-animation`.
