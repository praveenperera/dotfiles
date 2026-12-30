---
name: unslop-design
description: Audit and redesign an existing UI for consistency, usability, and visual hierarchy only when explicitly invoked.
disable-model-invocation: true
---

# Unslop design

Start with the task someone came here to finish. Identify what they need to notice first, what they can do next, and how they'll know it worked. Preserve the product's visual identity and existing capabilities.

## Audit the current screen

Capture the starting view at the sizes people use. Trace the main task and inspect the components, tokens, and variants behind it. With only a screenshot, distinguish visible issues from states you can't verify.

- Compare repeated elements side by side. Check shared edges, text baselines, icon alignment, borders, gaps, color roles, and emphasis. Find where the same role looks different or different roles look identical.
- Check default, hover, focus, pressed, selected, disabled, loading, empty, and error states where applicable. Look for layout shifts, missing feedback, and controls that only reveal themselves on hover.
- Walk the task without relying on prior knowledge. Can someone tell what's interactive, predict which object a control affects, and recover from a mistake? Prevent invalid actions and explain how to proceed.

## Redesign the screen

Fix repeated inconsistencies in the shared token or component that owns them. Check other consumers before changing a shared default.

- Use a 4/8-point spacing scale of 4, 8, 12, 16, 24, 32, and 48 for gaps, padding, and margins. Map these to platform units and named tokens. Use tighter spacing within a group and larger gaps between groups.
- Assign each text role a size, weight, and line height. Use one coherent icon family with explicit sizes, stroke weights, and alignment. Keep controls easy to target even when the glyph is small.
- Define concrete color, border, radius, elevation, shadow, and interaction tokens for the variants the screen needs. Make focus visible and status legible without color alone.
- Remove redundant labels, competing actions, decorative containers, and separators where grouping already communicates the relationship. Keep accessible names, essential context, and cues that explain unfamiliar actions.

Implement the redesign when asked to change the UI. For a critique or static reference, provide a concrete revised layout within the requested scope.

## Verify and hand off

Compare the same task before and after at matching sizes. Check keyboard navigation, long content, and relevant state transitions. For each major change, pair the original friction with the change and its effect on the task. Include the final spacing, typography, icon specifications, and changed component tokens. Mark anything unverified.

Adapted from [Sujay Raj's UI audit prompt](https://x.com/sujay__raj/status/2137911182065639748).
