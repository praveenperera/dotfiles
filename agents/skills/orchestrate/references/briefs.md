# Briefs

Resolve [model and review selection](agents.md) before launch. Use the target machine's provider instance from `homebased --json t3 projects`. Choose one command and specify the model and effort explicitly.

```sh
# default implementation and fixes
homebased t3 launch --child --project <project> --message-file <brief> \
  --provider <claude-instance> --model claude-opus-5-6 --model-option effort=high

# if the root switches to Astra high
homebased t3 launch --child --project <project> --message-file <brief> \
  --provider <codex-instance> --model gpt-6.3-astra --model-option reasoningEffort=high
```

For a remote child, pass `--machine <machine>` to both `t3 projects` and `t3 launch`. Homebased appends parent coordinates and wait/report commands. Set the effort option to the [selected effort](agents.md#default-routing). If you select `low`, give the exact expected result and checks in the brief. Honor user overrides.

## Required for PR-producing briefs

Do not send a PR-producing brief missing any of these:

- **Rules and progress:** Rules line pointing to `<run-dir>/TASKS.md` ("Rules"), and Progress line with this agent's progress file path.
- **Review loop.** Name the [first review skill](agents.md#default-routing), [review order and limit](review.md#review-order). Say which fixes trigger the next round. For direct security or money-handling changes, specify the [cross-model review pair](review.md#security-or-money-handling) instead (never Astra unless explicitly asked). Keep required repository reviews.
- **PR.** Open every orchestrated PR as a draft (`draft: true`) unless the user asked for ready, regardless of size or repo ship-plan settings. Only the root marks it ready when the user asks or authorizes merge.
- **Not yours:** every parallel branch touching adjacent files (by branch name), plus other excluded paths or work.

## Template

```markdown
<objective in 1-2 sentences>

Goal: <Goals row this moves, and how>
Scope: <files, PR, branch, or worktree you own>
Not yours: <other agents' scopes, parallel branches touching adjacent files, and excluded paths>
Constraints: <fixed design decisions and behavior that must stay unchanged. Leave other choices open, especially when there is a score, failing test or number to beat>
Time: aim for about <minutes>. Report early if the work will not fit; never skip required checks to meet it.
<keep one Rules line>
Rules (same machine): read <abs path to TASKS.md> ("Rules") and follow it; it overrides conflicts here. Do not edit it.
Rules (another machine): read "Rules" on <root ssh host> via `ssh <host> cat <abs path to TASKS.md>` (reread when told rules changed); it overrides conflicts here. Do not edit it.

Verification: <commands and pass condition>
Visual work only: <original drawings or screenshots>. List details that conflict between them. Inspect the rendered result at the target sizes. You may start one fresh read-only in-session critic (Opus 5.6 `high`) per round, two rounds max.
Progress (child thread only): update <abs progress file path> with completed work, remaining work and commit SHAs. For long runs, include the first implementation time and correction count.

<keep one Long work line>
Long work (child thread): follow ~/.agents/skills/homebased/references/t3.md. Submit long work and sleep with `homebased wait --long`. Send one `homebased thread report` only when done, failed, or blocked (never for a progress update).
Long work (T3 subagent): read-only leaf work finishing this turn. Start no waits or agents; report blocked if either is needed.

Review loop: after verification and before opening the PR, follow <first skill, reviewer order, efforts, trigger and total limit, or paired review path>. Use fresh read-only sessions and verify the reviewed content stayed unchanged. Report blocked if a concern survives two fixes. Include reviewer models, efforts and round counts in the final report. Keep findings out of reviewer prompts.
If stuck, record the revision, failed checks, attempts, last reviewer, next reviewer and remaining review rounds in the progress file. Report the blocker to the root for a decision.
PR: open a draft (`draft: true`) unless asked for ready. List known limits in its body. <No PR: omit this line and skip or name the review.>

Shared resources: do not delete files, reorder queues, rebase/merge other PRs, or take unowned locks; request them in your report.

Report a final state only, opening with one sentence on what this means for the goal:
- done: changed files, commits, check results, final review verdict (head SHA, model, effort), known limits, risks
- failed: failure, evidence, what was tried
- blocked: the decision or resource needed from the root
```

## Notes

- Root-side files (state file, PR bar, etc.) live on the root's machine. For remote agents (e.g., `forge`), use the remote Rules line and pass other root-side files via `ssh <host> cat <path>` or `scp <host>:<path> .`. Verify ssh read access once before the first remote brief. Never paste rules into a brief or message.
- Put each agent's progress file on its own machine and record machine and path in the state file (root reads it over ssh on replacement).
- Only child-thread briefs may grant nested delegation; when doing so, specify allowed model, effort, and review count.
