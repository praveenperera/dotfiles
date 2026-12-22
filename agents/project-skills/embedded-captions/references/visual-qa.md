# Visual QA

## Visual QA - preview BEFORE you render

`node scripts/preview-frames.cjs <project> [t…]` composites **faithful preview frames in ~2s each**
(caption layers screenshotted at seek-time + real video frame + matte occlusion + rail overlay = what
the final composite will look like at that moment). Default samples = each group/climax window.
A full render costs minutes - never use it to _discover_ layout problems.

Check the previews (`<project>/preview/sheet.png`) against this list - these are the failures the
geometric gates **cannot** catch:

1. **Washout** - light text over a bright region (window/sign/sky): unreadable → move the plane or change DNA/mode (bright scene → `ink`).
2. **Text-on-text** - captions over the scene's own text/graphics, or two caption groups colliding.
3. **Reading order** - on-screen vertical order must match spoken order; the hero must not sit below later words.
4. **Hero presence** - the climax should be BIG and visibly behind the subject (~30–55% occluded), not a floating label in a margin.
5. **Balance** - one coherent column/band, not scattered fragments; margins breathing; nothing clipped.

Then the **5 positive checks** in [reference-bar.md](reference-bar.md)
(poster test · timid test · one-glance hierarchy · scene handshake · dead-air audit) - the
failure list keeps a render from being broken; the positive list is what makes it _designed_.
Ship when both pass.

**Fresh-eyes review (recommended for anything user-facing):** you have confirmation bias about your
own layout. If you can spawn a subagent, give it ONLY the preview sheet + this checklist and ask for
PASS/FIX verdicts per frame ("review these caption previews against the 5-point checklist; answer
PASS or the specific fix per frame"). Apply fixes in plan.json / theme.json, recompile, re-preview -
each loop costs seconds. Render once, when the previews pass.
