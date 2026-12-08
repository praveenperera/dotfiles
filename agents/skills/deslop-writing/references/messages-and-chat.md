# Messages and chat

Outbound messages written as a person to other people: live chat, meeting or webinar Q&A, email, DMs, forum posts, and support tickets. Default to a cut. Match what a person would actually type in that channel instead of preserving every detail from an internal draft or spec. Skip the add-soul guide for routine operational messages; keep the tone plain and direct.

- **Lead with the point or ask.** Put the decision, request, update, or question in the first sentence, and keep background to what changes the reader's answer or next step.
- **Write in plain first person.** Use `I` or `we` (`Can we...`, `We hit...`) rather than third-person policy language (`Can a licensed user...`, `Enterprise accounts...`).
- **Match channel density:**
  - **Live chat and Q&A:** 1–2 short plain sentences per message (the point or ask, plus one brief reason when context helps). Avoid numbered `(1)/(2)` sub-items, bullet walls, and code blocks.
  - **Email, forum posts, and support:** more context is fine when it saves a round trip, still brief, scannable, and free of run-on multi-part asks.
- **Collapse related asks.** Apply the catalog's over-specification rules: ask one level up across the whole draft so you send fewer messages overall, drop caveats and narrower questions settled by the broader ask, and let the reply drive follow-ups instead of branching ahead.
- **Simplify without distorting the ask.** Drop parenthetical caveats, storage or implementation details, internal tiers, and section citations when plain language gets the same answer, but keep an exact term when it is the subject of what you are asking.

> Before: Following up on Section 4.2 of the migration guide and last month's office hours: can an Enterprise-tier account cache webhook payloads in a private regional store (encrypted at rest, excluding PII fields, with 7-day TTL) instead of re-fetching via the REST endpoint at runtime (and if not, how are rate-limit bursts handled during backfill)?
>
> After: Can we cache webhook data locally instead of calling the REST API?
