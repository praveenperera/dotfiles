---
name: apple-design
description: Build or review Apple-style web UI, including gestures, drag and swipe, sheets, springs, momentum, interruptible transitions, reduced motion, translucency, depth, typography, feedback, spatial consistency, and restraint.
---

# Apple design

Start motion from the current on-screen value, keep the user's velocity, project momentum forward, and let people grab or reverse it at any moment.

- Respond on pointer-down and track drags 1:1 from where they were grabbed.
- Never lock input during a transition. Use springs, not CSS transitions or keyframes, for gesture-driven motion.
- Default to critically damped springs. Add bounce only after a flick, throw or drag release.
- Exit along the path used to enter.
- Always support reduced motion, reduced transparency and increased contrast.

Read by task:

- [Response and gestures](references/response-and-gestures.md)
- [Springs, momentum and spatial motion](references/springs-and-momentum.md)
- [Materials, depth, sound and haptics](references/materials-and-feedback.md)
- [Accessibility](references/accessibility.md)
- [Typography](references/typography.md)
- [Principles, navigation, labels and process](references/principles.md) for whole-design reviews
- [Quick reference](references/quick-reference.md) for values
