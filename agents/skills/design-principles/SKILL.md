---
name: design-principles
description: Create, maintain, or audit project design decisions in DESIGN.md only when explicitly invoked.
disable-model-invocation: true
---

# Design principles

Write a short decision guide that lets a future contributor choose between two plausible approaches without having to ask the same question again.

Default to creating or refreshing DESIGN.md at the project root. Honor explicit targets and inherited guidance in monorepos. For audits or questions, report findings without editing.

## Choose the task

- When discovering principles or resolving conflicting guidance, [trace the evidence](references/evidence.md). Give explicit decisions and adopted guidance priority over recurring patterns. Keep proposals separate. If no decision is grounded, ask about the first consequential trade-off.
- When drafting or restructuring, [write for the next decision](references/writing.md). Preserve the existing document's purpose and organization.
- For a correction, identify what would have prevented the mistake. Distinguish a lasting rule from a one-off exception. Refine the existing principle at the narrowest useful scope. Reconcile stale examples and links while preserving unrelated edits and historical records.

## Verify

Test each principle against a realistic choice. If two people could follow it and reach opposite decisions, tighten the condition or surface the unresolved choice. Remove advice that changes no decision. Flag missing enforcement separately unless implementation is in scope.

Check links and review the diff. Leave an accurate guide unchanged. Report the file, decisions changed, and unresolved trade-offs.
