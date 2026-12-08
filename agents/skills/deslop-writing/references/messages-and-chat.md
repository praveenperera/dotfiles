# Messages, chat, and Q&A

Outbound messages written as a person to other people: live chat, meeting or webinar Q&A, email, DMs, forum posts, and support tickets. Default to a cut. Match what a person would actually type in that channel instead of preserving every detail from an internal draft or spec. Skip the add-soul guide for routine operational messages; keep the tone plain and direct.

## Ask one level up

Before rewriting individual questions, look for the single broader decision, answer, or reference that would settle several of them at once, even across different items or parts of a project.

- Ask that broader question instead, add one short plain sentence explaining why it came up, and drop every narrower question it settles.
- Combine overlapping asks rather than splitting a dense list into more messages or gluing unrelated questions together with `and`.
- Ask the main question first and let the reply drive follow-ups instead of branching ahead (`and if not, how do we...`).

## Match the channel

- **Live chat and Q&A:** combine overlapping items first so you send fewer messages overall, and keep each message to 1–2 short plain sentences (the ask, plus one brief reason when context helps). Write in plain first person (`Can we...`, `Should we...`) rather than third-person policy language. Avoid numbered `(1)/(2)` sub-questions, bullet lists, and code blocks.
- **Email, forum posts, and support:** more context is fine when it saves a round trip, but lead with the concrete ask in plain language and keep background to what changes the answer.

## Cut spec-dump clutter

- **Parenthetical caveats:** strip inline qualifications, alternatives, and citations tucked into `(...)`. Fold anything that changes the answer into a short plain clause; drop the rest.
- **Unnecessary detail:** cut implementation details, internal tiers, document section numbers, raw field names, and preemptive disclaimers when plain language gets the same answer.

> Before: Following up on Section 4.2 of the migration guide and last month's office hours: can an Enterprise-tier account cache webhook payloads in a private regional store (encrypted at rest, excluding PII fields, with 7-day TTL) instead of re-fetching via the REST endpoint at runtime (and if not, how are rate-limit bursts handled during backfill)?
>
> After: Can we cache webhook data locally instead of calling the REST API?
