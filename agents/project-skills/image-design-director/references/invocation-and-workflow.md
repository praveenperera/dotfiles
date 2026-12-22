# Invocation, quota and workflow

## Trigger and Quota Rules

- Use this skill only after explicit invocation with `$image-design-director` or an explicit request to use Image Gen/image-gen for UI design.
- Do not trigger this skill for ordinary frontend tasks such as building an app, fixing spacing, refactoring components, or restyling a screen when the user did not ask for Image Gen.
- Treat explicit invocation of `$image-design-director` or an explicit Image Gen UI design request as authorization to generate one concept immediately.
- Generate one strong concept by default when the user did not request alternatives.
- If the user asks to explore directions, options, variations, or concepts without giving a number, generate 3 concepts by default.
- Generate the exact requested count when the user gives one.
- Before generating more than 3 images, state the planned count and wait for approval unless the user explicitly requested that count.
- In Plan Mode, do not call Image Gen unless the user explicitly asks to generate now or explicitly invokes this skill for concept generation.

## Core Workflow

1. Gather the concrete UI requirements from the request, existing app, screenshots, plans, or code.
2. Read `imagegen-ui-concepts.md` when writing briefs, judging concept quality, planning assets, or extracting a design spec.
3. Use the installed `imagegen` skill/tool for authorized image generation. Follow its save-path, editing, transparency, and fallback rules.
4. Write a natural design-director brief, not a generic template. Include the requested surface, audience, exact visible content, structure, interaction model, visual system, implementation constraints, and negative constraints.
5. Generate the complete requested surface. For multi-section pages, dense apps, tools, dashboards, native interfaces, or game screens, use separate section/state/detail concepts when a single image would make text, controls, spacing, or assets unreadable.
6. Reject weak concepts before handoff: header-only concepts for full surfaces, cluttered or generic layouts, unreadable text, impractical assets, filler metrics, repetitive card stacks, and visual systems that cannot be implemented cleanly.
7. After generation, extract quick notes about each concept's direction, strengths, tradeoffs, and implementation implications.
8. Ask the user to approve or choose a concept before treating it as the implementation source of truth.
9. Extract a handoff spec from the accepted concept: visible copy, layout, palette, typography, spacing, component families, icon treatment, asset needs, interaction states, responsive behavior, and unresolved details.
