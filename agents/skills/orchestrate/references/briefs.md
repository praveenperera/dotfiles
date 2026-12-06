# Briefs

An agent knows only its brief. Use [use-agents](../../use-agents/SKILL.md) for what every brief must contain and for the model and runner. This file adds what an orchestrated run needs on top of that. A child thread's brief is its first message, sent with `homebased t3 launch --child --message-file <brief>`; homebased appends the parent's link and the `homebased thread report` command for its one report.

## Required in every PR-producing brief

Check these before sending. A brief missing one does not go out.

- **Rules and progress:** the Rules line pointing to `<run-dir>/TASKS.md`, section "Rules", and the Progress line with this agent's own progress file path.
- **Review loop:** an explicit Review loop line. The default is the loop in [sol-review](../../sol-review/SKILL.md), all before the PR opens: fresh, unguided Sol reviews at that skill's effort by round, its Fix / Known limit / Drop triage, and its stop rule instead of a fixed round count. The PR opens as a draft (`draft: true`) unless the user asked for ready. This holds for every orchestrated PR, however small, and overrides a repo's ship plan draft setting; the root marks a draft ready only when the user asks for ready or authorizes the merge.
- **Not yours:** each parallel branch that touches files next to this scope, by branch name (and its agent, if useful), along with what else the agent must not touch.

## Template

```markdown
<objective, in one or two sentences>

Goal it serves: <the row of the state file's Goals table this work moves, and how>
Scope you own: <files, PR, branch or worktree>
Not yours: <what other agents own, each parallel branch that touches adjacent files, and what you must not touch>
Decided approach: <the design choices already made>
<keep the one line for where the agent runs>
Rules (same machine as the root): read <absolute path to the state file>, section "Rules", and follow it. It overrides anything here that conflicts with it.
Rules (another machine): the state file is on <root's ssh host, such as main>, not on this machine. Read it with `ssh <host> cat <absolute path to the state file>`, section "Rules", and follow it; reread it the same way whenever the root says the rules changed. It overrides anything here that conflicts with it. Do not edit it.

Verification: <commands and the pass condition>
Progress (child thread; omit for a read-only T3 subagent): after each item, update <absolute path to the progress file> with what is done, what is left and the commit SHAs.

<keep the one line for the runner>
Long work (child thread): follow "Long work" in ~/.agents/skills/use-agents/SKILL.md. Submit long work yourself and sleep on it with `homebased wait --long`. Send one report with `homebased thread report` once you are done, failed or blocked; it settles this thread. A progress update, such as "downloads are running", is not a report.
Long work (T3 subagent): this is read-only leaf work that finishes in this turn. Start no waits and no agents; if the work needs either, report blocked. End the turn only with a final report.

Review loop: when the change is verified and before opening the PR, follow ~/.agents/skills/sol-review/SKILL.md on this branch<, with +terra> (or <provider and model>): fresh unguided reviews through delegate_task at its effort by round, its Fix / Known limit / Drop triage, and delta reviews until its stop rule. If a concern survives two fixes, report blocked with it as a design problem. Open the PR as a draft (`draft: true`)<, or ready if the user asked>, with the known limits in its body. <For a brief that produces no PR: skip review, or name the review.> Report the final verdict, not each round, with the head SHA it covered, the reviewer model and effort, and the known limits.

Shared resources: do not delete files, reorder queues, rebase or merge other PRs, or take locks that are not yours. List what you need in your report.

Report only a final state, and start it with one sentence on what the result means for the goal it serves:
- done: changed files, commits, check results, the final review verdict with the head SHA it covered and the reviewer model and effort, known limits, risks
- failed: what failed, the evidence, and what you tried
- blocked: the one decision or resource you need from the root
```

## Notes

- Do not mention context sizes, limits or compaction in a brief, or in a message to an agent. The root's watches handle compaction. An agent that knows its limit stops early to hand off.
- Point to the state file instead of pasting rules into the brief, so a correction lands in one place.
- The state file, the PR bar file and any other file a brief links to live on the root's machine. For an agent on another machine, such as `code.local`, use the "another machine" Rules line and give every other root-side file the same `ssh <host> cat <path>` form, or `scp <host>:<path> .` for a file it needs locally. Check once that the host can read the file over ssh before the first brief to that machine. Do not paste the rules into the brief or a message instead; a pasted copy goes stale at the next correction.
- Put an agent's progress file on the machine it runs on, and record that machine and path in the state file. The root reads it over ssh when it replaces the agent.
- Name the agent in any message that corrects it. When a correction applies to several agents, send it to each one.
- Only a child thread's brief may grant nested delegation. When it does, name the model and effort it may use and how many reviews it may start.
