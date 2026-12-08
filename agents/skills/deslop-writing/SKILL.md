---
name: deslop-writing
description: Draft or edit natural English prose, or audit it for formulaic AI patterns, while preserving facts and voice.
---

# Deslop Writing

Produce specific, direct prose without replacing the writer's voice with another generic style.

## Load the guides

Read [references/aiisms.md](references/aiisms.md) before drafting, rewriting, or auditing prose. Apply its tiered rules and final checks. Treat the catalog as editorial guidance, never as proof of authorship.

Also read the guide for the type of writing. It sets how much detail to keep, the expected structure, and whether add-soul applies:

- blog posts, READMEs, announcements, and other introductory writing: [references/blog-and-readme.md](references/blog-and-readme.md)
- docs under `docs/`, reference pages, guides, runbooks, and reproduce notes: [references/docs.md](references/docs.md)
- outbound messages and questions such as webinar or meeting chat Q&A, Slack/Teams messages, emails, DMs, forum posts, and support tickets: [references/messages-and-chat.md](references/messages-and-chat.md)
- agent output such as replies to the user, reports, PR descriptions, and issue comments: [references/agent-output.md](references/agent-output.md)

For other writing, such as fiction or academic papers, use the catalog and the brief alone.

When writing as Praveen Perera (his blog posts, project READMEs, or Avencera copy), also read [references/voice-praveen.md](references/voice-praveen.md) and treat it as the supplied voice sample.

For drafts and rewrites, also read [references/add-soul.md](references/add-soul.md) and apply it by default unless the type guide says to skip it. Skip its voice changes only when the user explicitly asks for a faithful cleanup, the same level of formality, a neutral or impersonal style, or no added soul, personality, warmth, opinion, or informality. A supplied voice sample controls how to add soul; the guide does not permit invented beliefs, identity, emotions, or experience.

## Choose the mode

Infer the mode from the request. Ask only when the requested output would materially differ.

- **Draft**: create prose from facts, notes, or an outline
- **Rewrite**: revise supplied prose while preserving its claims and recognizable voice. A **copyedit** keeps every detail; a **cut** drops secondary detail on purpose to fit the audience or channel. Treat requests to shorten, tighten, or retarget, as well as rewrites for conversational or length-constrained channels (blogs, READMEs, live chat, Q&A, short emails), as a cut, and follow the type guide's default otherwise.
- **Audit**: identify formulaic patterns without rewriting the whole piece

## Establish the brief

Identify the goal, audience, channel, intended action, length, required facts, and any supplied voice samples. Use the requested structure when it serves the content. Do not impose essay, list, or marketing-copy conventions on another format.

When source material is incomplete, do not fill gaps with generic claims. Ask for information only when it is necessary to produce a truthful result; otherwise make the narrowest reasonable edit.

## Preserve invariants

Separate accuracy from retention.

Accuracy is absolute. Never alter, distort, or fabricate anything you keep:

- names, numbers, dates, chronology, quotations, technical terms, and instructions
- claims, causal relationships, uncertainty, modality, and negation
- actors, motives, permissions, obligations, and intended consequences
- stance, humor, dialect, contractions, cultural markers, and intentional repetition
- required headings, calls to action, citations, and channel constraints

Retention depends on the mode. A copyedit keeps every detail. A cut keeps the core claim, ask, or evidence the reader needs to act, and drops secondary detail entirely: side caveats, document/FAQ section numbers, redundant edge cases, secondary numbers, micro-benchmarks, intermediate bug counts, and verification receipts, pointing to a linked doc or table when one exists and collapsing overlapping micro-questions into one root ask when the channel calls for brevity. Dropping a detail is allowed, and so is a clearly marked approximation in introductory prose (`around 26 seconds`, `~40 s`, `over 2.1 billion`) when the exact figure stays in a table, diagram, or linked doc. Silently changing an exact figure, or rounding, merging, or paraphrasing it into something the source does not say, is not.

Do not normalize regional English toward American English. Do not add slang, typos, fragments, anecdotes, emotion, or personal experience merely to simulate humanity. A deliberate fragment can stay or be added when the add-soul guide supports it and the speaker and channel permit it. Do not replace empty rhetoric with a new fact, instruction, motive, or consequence; delete it when the source provides no concrete meaning to preserve. Never promise human authorship or detector evasion.

## Edit from meaning

1. Identify the main claims and concrete evidence.
2. Fix the structure before the sentences: merge thin sections, collapse overlapping micro-questions into the root ask, cut redundant tables and recaps, and match the target length and detail level. Paragraph-by-paragraph rewrites inside an AI outline still read like an AI outline.
3. When cutting technical writing, cut redundant tables, secondary numbers, and prose summaries first. Keep code snippets, data layouts, and diagrams that show the actual artifact; never replace them with a paragraph describing them.
4. Draft or reconstruct the passage from those claims instead of swapping synonyms sentence by sentence.
5. Remove core formulas from the catalog unless quoting or discussing them.
6. Change contextual signals only when they are repeated, imprecise, ornamental, or wrong for the voice and format.
7. Prefer exact nouns, simple verbs, named sources, and concrete consequences.
8. Let syntax, sentence length, and formatting follow the thought. Do not manufacture randomness.
9. Compare the result with the invariants and run the catalog's final checks.

## Return the requested artifact

### Draft

Return finished copy in the requested format. Separate supplied facts from inference. Add only explanations that follow necessarily from the supplied material; do not invent operators, recovery behavior, motives, or intended uses. Omit a preamble, editing notes, source labels, and self-evaluation unless the user asks for them.

### Rewrite

Return only the revised prose by default. Preserve facts and intent rather than silently correcting or expanding them. Ask a focused question before making a change that would resolve a meaningful ambiguity or alter a claim.

### Audit

Report only actionable findings. Use a compact table with `Excerpt`, `Pattern`, `Why it weakens the prose`, and `Suggested revision`. Distinguish core formulas from contextual signals and never infer AI authorship from style alone. When conspicuous contextual features are legitimate, include a `Keep` row for each so the audit does not imply they should be removed.

## Handle conflicts

Follow explicit user, publication, brand, legal, accessibility, and genre requirements over this skill's defaults. If a required phrase matches the catalog, keep it. If preserving voice conflicts with clarity, correct only what blocks the intended reader and retain the writer's recognizable choices.
