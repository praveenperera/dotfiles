# Choose questions

## Facts are yours, decisions are theirs

Before asking anything, look it up. Read the code, docs, tests, config, plan files, earlier conversation, and the user's standing instructions. Delegate broad sweeps to a subagent and keep asking questions that do not depend on its result while it runs.

Never ask the user for a fact you could find. Ask only for intent, priorities, scope, taste, tradeoffs, and context that lives in their head.

## The question gate

Ask a question only when all three hold:

1. Evidence cannot answer it.
2. The plausible answers lead to different plans. If every answer produces the same next step, it is not a question.
3. A wrong guess is costly: hard to reverse, user-visible, a risk to data or security, or a cause of rework across several later decisions.

When 1 and 2 hold but 3 does not, decide it yourself and add it to the assumptions ledger. When 1 fails, state the finding instead of asking.

These are never worth a question:

- Generic checklist prompts with no specific tie to this plan, such as "what about security?" or "should this scale?"
- Anything the user already said, or that their goal or standing instructions settle
- Multiple choice with one sensible option and filler alternatives
- "Should I add tests or docs or error handling?" when the conventions already answer it
- Confirmation of something you are already confident about

## Where to dig

Depth means following the decisions that carry weight, not covering more topics. Spend questions where the user's picture is most likely to be incomplete or wrong:

- Premise: is this the right problem, and what would make the whole plan unnecessary?
- Boundaries: what is explicitly out of scope, and who or what else touches this?
- Failure: what happens on partial failure, retry, rollback, or bad input, and what will the user see?
- State and data: lifecycle, migration, cleanup, and what existing data looks like on day one
- Irreversibility: public APIs, formats, schemas, and anything that is costly to change once shipped
- Done: what observable result means it works, and how will it be verified?
- Regret: run a pre-mortem. If this fails in three months, what was the most likely cause?

Before each round, form your own view of the strongest objection to the current plan. When it survives the evidence check, put it to the user as a question rather than keeping it to yourself.
