# Run rounds and close

## Rounds

Model the plan as a tree of decisions in which each choice opens the choices that depend on it. The frontier is every open decision whose prerequisites are settled.

Each round, ask up to four frontier questions, most consequential first, through the host's user-input tool (`AskUserQuestion` in Claude Code). If the host has no such tool, ask in chat with the questions numbered. Leave a question for a later round when its answer depends on another question still open in this round.

For every question:

- Start with the evidence you found and why the decision matters, in one or two sentences.
- Give concrete options with their tradeoffs, and put your recommendation first.
- Make the question stand alone, because the user may see only the question dialog.

After each round:

- Fold the answers into the working plan, or into the spec file if there is one.
- Check new answers against earlier ones and against the evidence. If they conflict, say so once, cite what conflicts, and let the user decide.
- When an answer is vague on a decision that carries weight, ask one sharper follow-up instead of moving on. If the user cannot answer it, treat that as a finding: the plan is not ready in that area.
- Recompute the frontier. Settled decisions open new questions, and some old ones stop mattering.

## Assumptions ledger

Keep a running list of decisions you made without asking, each with a one-line reason. Show the new entries briefly at the end of each round so the user can veto any of them in one reply. The ledger is where obvious questions go instead of being asked, so the user still sees every choice.

## Stop

The session ends when the frontier is empty and every material decision is settled by evidence, by the user, or by an accepted assumption, or when the user ends it.

Then give a short closing summary: the decisions, the assumptions the user has not vetoed, the open risks, and any deferred follow-ups. When editing a plan or spec file, write the result into it, preserve YAML frontmatter with `status: refining` while active and `status: refined` when done, and put valuable non-blocking follow-ups in `next.md` beside it. Do not start implementing until the user confirms that the summary matches their understanding.
