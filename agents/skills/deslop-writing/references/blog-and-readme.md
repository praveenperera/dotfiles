# Blog posts and READMEs

Both introduce a project to a reader deciding whether it matters to them. Default to a cut: keep the headline claims, the evidence behind them, and what the reader needs to try it, and link to `docs/` for the rest. Apply the add-soul guide.

## READMEs

Keep a README small: what the project is, why it exists or what it beats (one headline number at most), how to install it, a minimal working example, and links into `docs/`. Move benchmark tables, methodology, architecture notes, limitation lists, and roadmaps to `docs/`. A README that needs a table of contents is too long.

## Blog posts

Make one argument. Merge sections that cannot carry their own heading. Cut a table that repeats what the prose already shows, and cut prose that restates an adjacent table or diagram. Let the table carry the exact breakdown and keep the prose to the takeaway instead of piling four to six figures into one paragraph (`26.9 s, 25.8 s, 0.5 s, ~27,800, 284`). Show the actual code, data layout, or diagram rather than a paragraph describing it.

### Teaser summaries before the body

Watch for numbered surprises or takeaways placed before the first section, such as `Two things surprised me. First, ... Second, ...` right above a table of contents. The post then says everything twice before section 1 starts. Open with the problem or result and let the body deliver the insight.

### Academic ending template

Blog posts drift into a paper's closing sequence: a `Limitations` wall of bold-label bullets, a `Related Work` section opening `Generating X isn't a new idea...`, a balanced incumbent-praise paragraph (`X is still the reference... Y is great for... Z takes a different route... Ours is for when...`), then a `What's next` roadmap of bold-label bullets.

Put real limitations where they bite. Name a competitor only where the comparison changes the reader's choice, and say plainly when to use it instead. Give future work a sentence or two, or cut it.

## Formatting

Rewrite bold-label bullet walls (`- **Bold label.** Explanation.`) as plain prose or unlabeled bullets, especially under `Limitations` and `What's next`. Use a list only for a real set or sequence, and a table only when the reader compares repeated fields across rows.

In a benchmark or comparison table, mark the baseline `1×` and put the speedup inline in the faster columns (`3.1 s (4.2×)`). The gap then reads at a glance, with no sentence needed to restate it.
