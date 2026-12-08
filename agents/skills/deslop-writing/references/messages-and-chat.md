# Messages, chat, and Q&A

Outbound messages written as a person to other people: webinar or meeting chat Q&A, Slack/Teams messages, emails, DMs, forum posts, and support tickets. Default to a cut. Match what a person would actually type in that channel rather than preserving every detail from an internal draft or spec. Skip the add-soul guide for routine operational messages; keep the tone plain and direct.

## Combine and ask the root question

Combine related questions across the whole draft into fewer, single-part root asks instead of keeping one message per original item, splitting a dense list into even more messages, or gluing two questions together with `and`.

- Look for a single one-part question whose answer resolves several items at once (a missing schema, validator, scoring script, or policy doc). When the same artifact would resolve questions across multiple tasks or components, widen one ask to cover all of them instead of asking per task. Drop the individual sub-questions it would answer, and add one short plain sentence naming the main conflict or gap so the ask isn't blunt (`is X or Y official, and can you share the scoring script?` → `Can you share the scoring script? The FAQ and rubric disagree on a few metrics and edge cases.`).
- Five format questions about field names, array syntax, and empty/null values across endpoints collapse into one ask: `Are you releasing an official OpenAPI spec or validator for all endpoints? The docs conflict on a few field names and empty values.`
- Aim for fewer messages than the draft started with. A 7-question draft should usually shrink to 3–4 short questions, not split into 10 one-liners.
- Do not ask conditional follow-ups in advance (`and if not, must we X, and if so, how do we Y?`). Ask the primary question first and let the reply drive any follow-up.

## Match the channel

- **Live chat and webinar Q&A:** combine overlapping items first so you send fewer messages overall, and keep each message to 1–2 short plain sentences (the ask, plus one brief reason when context helps). Write in plain first person (`Can we...`, `Should we...`) rather than third-person policy language (`Can a licensed team...`, `Can Enterprise accounts...`). No numbered `(1)/(2)` sub-questions, no bullet lists, no code blocks, and no multi-clause legal framing. Moderators skip or skim dense walls of text.
- **Email, forum posts, and support tickets:** more context is fine when it saves a round trip, but lead with the concrete ask in plain language and keep background to what changes the answer. Group related asks cleanly instead of packing several questions into one run-on sentence.

## Cut spec-dump clutter

- **Parenthetical stuffing:** strip inline caveats, alternatives, and citations tucked into `(...)` (`(vs. ...)`, `(excluding ...)`, `(kept non-public, ...)`, `(as in the PDF)`). If a qualifier actually changes the answer, make it a short plain clause; otherwise drop it.
- **Implementation details and sub-tiers:** drop storage locations, edition/tier qualifiers, and runtime phrasing (`store a local derived index of X Tier 0 and Y US Edition in our private bucket, or do lookups have to go through the API at runtime`) when a plain ask (`index X and Y instead of calling the API`) gets the same answer.
- **Document and section IDs:** drop FAQ numbers, date stamps, and spec citations (`Section 4.2`, `Nov 5 Q&A`) unless the recipient needs the exact pointer to find a contradiction.
- **Raw field literals and compliance disclaimers:** use plain words instead of schema wildcards, JSON snippets, or preemptive legal assurances unless that exact string or rule is the thing you are asking about.

> Before: Following up on Section 4.2 of the March migration guide and last month's office hours: can an Enterprise-tier account cache webhook payloads in a private regional store (encrypted at rest, excluding PII fields, with 7-day TTL) instead of re-fetching via the REST endpoint at runtime (and if not, how are rate-limit bursts handled during backfill)?
>
> After: Can we cache webhook data locally instead of calling the REST API?
