# Handoff, implementation and visual QA

## Handoff and Implementation Guidance

- Treat an accepted concept as a visual spec, not a mood board.
- Do not reinterpret palette, typography, spacing, hierarchy, container model, icons, or image treatment for taste after approval.
- If implementation happens in the same task, follow the repo's existing framework and conventions. Keep this skill focused on visual fidelity and design-system extraction, not framework selection.
- Implement from extracted tokens and reusable component families so repeated UI elements remain consistent.
- Preserve the accepted concept's white/off-white/dark/tinted background choice exactly.
- Do not add color overlays, decorative gradients, cards, floating panels, or visible copy that the accepted design did not show unless the user approves the deviation.
- When icon fidelity matters, match metaphor, filled vs outline style, stroke weight, size, color, alignment, spacing, and states. Use existing icon sets only when they match the concept.

## Visual QA When Coding

Use strict visual QA only when code is implemented from a generated concept.

- Verify the rendered UI in a browser or platform-appropriate preview, including desktop and a mobile or narrow viewport when relevant.
- Compare the latest rendered screenshot with the accepted concept using `view_image` on both in the same QA pass.
- Check at least five concrete comparison points: copy, layout, typography, palette, spacing, asset treatment, icon treatment, responsive behavior, and interaction state.
- Write a short fidelity ledger before final handoff: mismatch, concept evidence, render evidence, and fix made or reason not fixed.
- Keep iterating on visible drift until the implementation is faithful enough for design sign-off or a concrete blocker remains.
- Remove temporary QA artifacts unless the task explicitly asks to keep them.
