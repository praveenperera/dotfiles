---
name: slideshow
description: >
  Author a HyperFrames slideshow - a presentation, pitch deck, or interactive
  deck with discrete slides, fragment reveals, branching, hotspot navigation,
  and built-in presenter mode with speaker notes; also converts an existing
  page into a deck. Output is a navigable deck, not a rendered MP4. If the
  user didn't explicitly ask for a slideshow, confirm before authoring.
  Unclear → /hyperframes.
---

# Slideshow

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Read `/hyperframes-core` first. A slideshow is a normal composition plus one `application/hyperframes-slideshow+json` island that defines slides, notes, fragments, hotspots and branches.

1. If the user did not explicitly ask for a slideshow, explain what it is and ask, even in autonomous mode. See [intent and output](references/intent-and-output.md).
2. Declare scenes and the island per the [schema](references/schema.md).
3. Follow the [slide writing rules](references/slide-writing.md): full-sentence claims, one idea and one visual per slide, nothing under 40px.
4. Run `npx hyperframes lint`, then `validate`. Treat every error and `StaticGuard` message as a blocker.
5. Hand off with `npx hyperframes present <project-dir>`, per [validation and handoff](references/validation-and-handoff.md).

Never `render` a deck to MP4: it silently keeps only the first scene.

Read by task:

- [Porting a page](references/porting-pages.md): keep its design, motion and media behavior
- [Fragments and branching](references/navigation.md)
- [Player, presenter mode, screen sharing, media and mute](references/player-and-presenting.md)
- [Worked example](references/worked-example.md)
- [Standalone harness](references/standalone-harness.md): only without the engine
