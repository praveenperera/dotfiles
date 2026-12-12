# Briefs

Resolve [model and review selection](../../use-agents/SKILL.md#default-routing) before launch. Use the target machine's provider instance from `homebased --json t3 projects`. Pass the selected model and effort explicitly so a project's saved default cannot change the assignment. For the default implementation child, use

```sh
homebased t3 launch --child --project <project> --message-file <brief> \
  --provider <codex-instance> --model gpt-6.3-astra --model-option reasoningEffort=high
```

For a remote child, pass `--machine <machine>` to both `t3 projects` and `t3 launch`. Homebased appends parent coordinates and wait/report commands. Change the launch options when the user chooses another model or effort.

## Required for PR-producing briefs

Do not send a PR-producing brief missing any of these:

- **Rules and progress:** Rules line pointing to `<run-dir>/TASKS.md` ("Rules"), and Progress line with this agent's progress file path.
- **Review loop.** For security or money handling, replace the entire template review line with [sol-review](../../sol-review/SKILL.md#rounds) using Sol `xhigh` and Terra `max` in parallel, regardless of implementer. For other changes, default to [opus-review](../../opus-review/SKILL.md) for Astra and [sol-review](../../sol-review/SKILL.md) for Opus or Neon. For any override, including [neon-review](../../neon-review/SKILL.md), replace the entire line. Specify the allowed rounds and keep required repository reviews.
- **PR.** Open every orchestrated PR as a draft (`draft: true`) unless the user asked for ready, regardless of size or repo ship-plan settings. Only the root marks it ready when the user asks or authorizes merge.
- **Not yours:** every parallel branch touching adjacent files (by branch name), plus other excluded paths or work.

## Template

```markdown
<objective in 1-2 sentences>

Goal: <Goals row this moves, and how>
Scope: <files, PR, branch, or worktree you own>
Not yours: <other agents' scopes, parallel branches touching adjacent files, and excluded paths>
Approach: <decided design choices>
<keep one Rules line>
Rules (same machine): read <abs path to TASKS.md> ("Rules") and follow it; it overrides conflicts here. Do not edit it.
Rules (another machine): read "Rules" on <root ssh host> via `ssh <host> cat <abs path to TASKS.md>` (reread when told rules changed); it overrides conflicts here. Do not edit it.

Verification: <commands and pass condition>
Progress (child thread only): after each item, update <abs progress file path> with done, left, and commit SHAs.

<keep one Long work line>
Long work (child thread): follow "Long work" in ~/.agents/skills/use-agents/SKILL.md. Submit long work and sleep with `homebased wait --long`. Send one `homebased thread report` only when done, failed, or blocked (never for a progress update).
Long work (T3 subagent): read-only leaf work finishing this turn. Start no waits or agents; report blocked if either is needed.

Review loop: after verification and before opening the PR, follow ~/.agents/skills/opus-review/SKILL.md. Use fresh delegate_task sessions for Opus high, one Opus high delta after fixes and one final Neon high general review only after substantive delta fixes. Forbid edits and verify the reviewed content stayed unchanged. Report blocked if a concern survives two fixes. Report only the final verdict.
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
