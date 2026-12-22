---
name: go-faster
description: "On $go-faster, /go-faster, or scheduled passes, prune agent-added rules from instructions, run state, and scheduled prompts. Keep user-requested rules, incident-backed rules, and links to code checks."
disable-model-invocation: true
---

# Go faster

Long runs pile up rules that agents made up. Most slow every later agent down, and copies drift until they contradict each other. This pass only removes or merges rules.

1. List every rule with its file and commit from instruction files, run state and scheduled prompts: [find](references/find.md).
2. Decide each one, using [sort](references/sort.md) for details, copies, contradictions, audits and gates:
   - the user asked for it: keep it once
   - code enforces it: replace it with a one-line pointer
   - an incident backs it: keep one scoped copy
   - anything else: delete it
3. Keep rules that guard secrets, account safety or data loss even without a found request, and list them under "needs the user". Never remove a scheduled audit's mandate or checks.
4. Edit in place, preserve unrelated changes, and commit by each repository's rules (`cmd git commit-paths` where its `CLAUDE.md` says so).
5. Send the run's orchestrator thread one short message naming removed rules and where kept ones live.
6. Report a table of each rule, its location, verdict (kept, pointer, merged, deleted) and reason, with "needs the user" first.

If a mistake keeps happening, propose a test, guard or type instead of prose.
