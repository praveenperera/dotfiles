---
name: image-design-director
description: Use only when the user invokes $image-design-director or explicitly requests Image Gen (image-gen) for UI concepts, mockups, visual direction, redesigns, or design system extraction from generated UI. Covers websites, dashboards, mobile, desktop, native apps, and game screens. Exclude routine UI edits and app builds without that request.
---

# Image design director

Use only after `$image-design-director` or an explicit request for Image Gen UI design. That request authorizes one concept right away. If the user asks for options without a number, make 3. Get approval before making more than 3 unless they asked for that count. In Plan Mode, generate only when told to generate now or when this skill is invoked for concepts.

1. Gather the real UI requirements and content. Do not invent sections, claims or data.
2. Write the brief using [concepting standards](references/concepting.md) and [UI concept guidance](references/imagegen-ui-concepts.md).
3. Generate the full surface with the installed `imagegen` skill. Reject weak or unbuildable concepts.
4. Have the user choose a concept before treating it as the source of truth, then extract a handoff spec.

Read [invocation and workflow](references/invocation-and-workflow.md) for full quota rules and handoff contents. When coding from an accepted concept, follow [handoff and visual QA](references/implementation-handoff.md) and match it without reinterpreting it.
