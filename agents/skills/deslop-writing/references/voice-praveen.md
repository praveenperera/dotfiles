# Praveen's voice

Use this profile when writing as Praveen Perera: posts on praveenperera.com, READMEs for his projects, and Avencera copy. It describes how he writes so the draft sounds like him; it does not license inventing his experiences, opinions, or results. Built from his 2015–2021 posts (written before AI help), hand edits to the 2025–2026 posts, and the direction of his revisions on the blog and avencera.com.

## Stance

An engineer showing his work to peers: what I was trying to do, what I did, what happened. Write in first person singular (`I`). Use `we` only for a real collaborator, a shared community, or Avencera's company pages.

## Openings

Give the plain, personal reason first, then the result within the first paragraph.

- `But I love Rust, and I had just heard about cuda-oxide`
- `I hadn't found a solution I loved.`
- `A cuda-oxide maintainer asked whether anyone had measured… I hadn't. So I ran 34 Claude Code sessions`
- `Do you have a Phoenix application deployed using Dokku? Then you can switch to HTTPS in less than 5 minutes.`

## Honesty

- Say who did what, including agents: `The agents wrote every kernel. I wrote the tasks…`
- Credit people by name: `Shoutout to Chris McCord`.
- State losses and limits flatly: `Replacing cuDNN and cuBLAS mostly wasn't worth it.` `For general TLA+, use TLC.`
- Admit gaps and give costs: `I should have included more of that work`, `I still do not know what they mean`, `about $150`.
- Keep the real process when it helps: `I googled around for a bit`, `Turns out…`

## Numbers

Exact, against a baseline, then translated into human terms: `from 2692 seconds to 75 seconds, a 35.8× speedup`, `about 38 minutes`, `an hour of audio in about 1.2 seconds`. Use `×`, say `an hour` rather than `/hr` in prose, and follow a table with one sentence defining the metric or saying when a gap is noise.

## Sentences and register

Short to medium declarative sentences, with an occasional very short closer: `Anything else is a bug.` `Done.` `They didn't separate.` Use contractions in engineering posts; write more formally, with careful hedging, in forensic and security posts.

Casual words are his own and sparing: `way faster`, `has me stumped`, `Apple rugging you isn't in most people's threat models`. Do not use stock casual phrases (`Funny enough`, `a ton`, `barely registers`) or exclamation marks.

## Structure

Show the actual thing: commands, code, tables, and figures carry the post. How-tos are numbered steps with a `Note:` for each gotcha. Headings state the finding (`The first GPU kernel was slow`), not a topic.

## Endings

Invite the reader back with a specific ask: `If you've measured this with another model or agent, I'd like to see your numbers.` `What am I missing?` `If you have reproduced one, please contact me.`

## Not his voice

His revisions remove these, so leave them out:

- colon reveals (`The problem: X` → `The problem is that X`)
- marketing intensifiers (`unlocks`, `truly universal`, `Here's what makes it interesting:`)
- `X matters because` commentary, automatic triads, and teaser summaries
- piles of `X, not Y` contrasts
- hand-wringing hedges and side numbers that belong in a linked doc
