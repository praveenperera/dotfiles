---
name: design-principles
description: Create, refine, or audit a project's DESIGN.md when asked to capture design principles, resolve recurring trade-offs, or turn a correction into lasting project guidance. Use for product and engineering decisions. Skip routine implementation and visual styling requests.
---

# Design principles

Write a short decision guide that lets a future contributor choose between two plausible approaches without having to ask the same question again.

## Find the decisions

- With no arguments, create or refresh DESIGN.md at the project root. Respect an explicit target. In a monorepo, use the owning project's scope and read inherited guidance. For an audit or a question, report findings without editing.
- Read local instructions, existing design documents, README, goals and relevant decision records. Follow links to the tests, code or history that clarify a real choice. If DESIGN.md already serves another purpose, preserve it and integrate compatible guidance or link to the existing decision guide.
- Start with explicit user decisions and accepted project guidance. Use recurring corrections, tests and implementation patterns to discover candidates. A widely used workaround can still be a workaround. Never infer a priority order from frequency or silently treat drift as a policy change.
- When evidence conflicts, identify the concrete choice and who it affects. Apply an explicit superseding decision. Otherwise preserve settled guidance, report the conflict and ask only if it blocks useful work. Offer a specific pair of options with their costs. Keep unconfirmed proposals out of settled guidance.
- If the project has no grounded decisions yet, ask about the first consequential trade-off instead of writing a generic template.

## Write for the next decision

For a new file, start with the project name and scope. Use only sections that earn their place. Keep existing organization when updating.

- **Principles** state what to choose, under what conditions, and why. Include a concrete consequence or counterexample where scope could be misunderstood.
- **Trade-offs** say which concern wins in a specific conflict, what cost is accepted and when the decision changes. Use a global ranking only if the project has actually adopted one.
- **Invariants** state what must remain true and link to the type, check or test that enforces it when one exists.
- **Non-goals** record intentional exclusions that prevent recurring scope debates. An absent feature alone proves nothing.
- **Rationale** explains surprising commitments. Link to detailed decision records or measurements instead of copying them.

For example, if a project explicitly prioritizes offline access over freshness for saved articles, write “Open the saved copy immediately, even on a slow connection. Show when it was saved and refresh in the background.” This settles whether opening an article can wait for a network request. It says nothing about publishing edits.

Keep setup in README, agent workflow in AGENTS.md and measurable targets in GOALS.md or their existing equivalents. Link where needed. Avoid duplicating global standards unless the project makes a specific choice about their application.

## Maintain the guide

- For a correction, identify the decision that would have prevented the mistake. Distinguish a lasting rule from a one-off exception. Refine the existing principle at the narrowest useful scope.
- When a decision changes, replace stale wording and reconcile affected examples and cross-references. Preserve unrelated edits and historical decision records. Flag missing mechanical enforcement separately unless implementation is in scope.
- Test each changed principle against a realistic choice. Could two people follow it and still make opposite decisions in that case? Tighten the condition or surface the unresolved choice. Remove generic advice that changes no decision.
- Review the diff and verify links. Repeating the request with no new evidence should produce no changes. Report the file, decisions changed and any unresolved trade-offs. If the guide already fits, leave it alone.
