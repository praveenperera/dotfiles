---
name: use-agents
description: Model roster and routing notes for delegating work to Opus 5.5, GPT-6.1 Sol, GPT-6.3 Astra, Sonnet 5.5, and Haiku 5.5 subagents, and Grok for reading X posts. Use when the user says "use agents", "use subagents", names which providers or models to delegate to (for example "only Claude agents", "mostly Opus"), or invokes $use-agents.
disable-model-invocation: true
---

# Use Agents

This skill is informational. It describes the models Praveen uses, what each is good at, and how to launch them. The user's stated mix decides which models to use; this skill decides what to send to each one inside that mix.

## Budget

Praveen has two Claude Ultra plans and one $100 Codex plan. Claude capacity is plentiful, so Opus 5.5 does most delegated work. Sol and Astra share the single Codex plan, so spend it on reviews and rare second opinions, not on implementation or exploration.

## Apply the user's mix

- With no stated mix, use the default routing below
- "Only Claude" restricts every agent to Claude; route inside it with the provider sections below
- "Only Grok" still limits Grok to reading X posts through the `ask-grok` skill. Grok takes no analysis, review or implementation, so ask which provider should take that work
- "Mostly X and Y" or "prefer X" makes those the default models; use another model only when the task needs a strength the preferred models lack, and say why
- A named model and effort level always wins over these defaults
- Keep the selection for the rest of the session until the user changes it
- If a selected model is unavailable, report it; do not silently substitute another model or a lower effort

The root thread keeps scope, design decisions, integration, and acceptance. The agent terms in your instructions name the runners: in-session subagent, T3 subagent, child thread, and worker. Give each agent you start a self-contained prompt with the objective, owned scope, excluded scope, decided approach, verification commands, stop conditions, and a final report of changed files, check results, and risks. Do not give two writing agents overlapping scope. Inspect every agent's diff; its report is evidence, not proof. Under [orchestrate](../orchestrate/SKILL.md), the implementer's review loop stands in until an irreversible decision needs the diff.

## Roster

| Model                                              | Use for                                                                                                                                                                                                                                     | Launch                                                                                                                                     |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| Claude Opus 5.5 (`claude-opus-5-5`)                | Default model for most work: implementation, tests, migrations, fix passes, bug investigation and root-cause analysis, codebase triage, exploration, verification, computer use, long unattended builds, heavy rewrites, and front-end work | Claude Agent tool with `model: opus`, or [claude-cli.md](references/claude-cli.md) with `claude-opus-5-5` when a specific effort is needed |
| GPT-6.1 Sol (`gpt-6.1-sol`) at `xhigh`             | Code review, read-only. One fresh review of a finished change set before acceptance (use `gpt-6.2-sol` only when explicitly requested)                                                                                                      | [codex-native.md](references/codex-native.md) in Codex; [codex-cli.md](references/codex-cli.md) elsewhere                                  |
| GPT-6.3 Astra (`gpt-6.3-astra`) at `low` or `high` | Second opinion only, read-only, and sparingly: a big architecture or design decision, or when the root is stuck after its own attempts. The root keeps the decision. `low` for a focused question, `high` for a broad or high-risk one      | [codex-native.md](references/codex-native.md) in Codex; [codex-cli.md](references/codex-cli.md) elsewhere                                  |
| Claude Haiku 5.5 (`claude-haiku-5-5`)              | Optional. High-volume mechanical fan-out where following the prompt literally is enough and a cheap check proves it, such as renames, fixtures, inventories, and repeated transforms across many slices                                     | Claude Agent tool with `model: haiku`, or [claude-cli.md](references/claude-cli.md) with `claude-haiku-5-5`                                |
| Claude Sonnet 5.5 (`claude-sonnet-5-5`)            | Optional, at the root's discretion. Well-scoped work where Opus would be more than the task needs, such as bounded implementation with a cheap check, investigation, or verification                                                        | Claude Agent tool with `model: sonnet`, or [claude-cli.md](references/claude-cli.md) with `claude-sonnet-5-5`                              |
| Grok 4.5 (`grok-4.5`) at `high`                    | Reading X posts only. Never analysis, review, or implementation                                                                                                                                                                             | `ask-grok` skill                                                                                                                           |

Do not use these unless the user names them: Claude Fable (any version), GPT-6 Luna, GPT-5.6 Sol, or Sol for implementation/exploration. When the user explicitly asks for Sol implementation, decompose into bounded passes after the root decides the design, default Sol to `low` reasoning (never ask Sol to discover architecture), and inspect its diff + run checks in the root. When the user explicitly asks to consult Fable outside T3, run `claude -p --model fable --effort high --permission-mode plan --no-session-persistence` without steering it.

Outside T3, run Claude agents as workers through the Claude CLI with `homebased` by default; see [Choose the runner](#choose-the-runner). The CLI also sets an explicit effort. The Claude Agent tool selects the model but inherits the session effort, so keep it for short tasks where the session effort is acceptable.

## Default routing

Send work to **Opus 5.5** unless another row of the roster fits better. Pick the effort from [Opus 5.5 effort levels](#opus-55-effort-levels).

Use **Sonnet 5.5** when you judge that Opus is more than the task needs, such as a bounded pass with a decided approach and a cheap check, or a long agent loop where the cheaper model is good enough. If a Sonnet pass fails its check twice on the same defect, rerun it on Opus.

Use **Haiku 5.5** only for wide mechanical fan-out, where many cheap slices finish faster than a few Opus runs and a check catches every mistake. Haiku is priced at $0.10/$0.50 per MTok only while the prompt stays under 100K tokens; above that it costs five times as much, while its auto-compaction only starts at 256K. So split the work into slices that each finish well under 100K tokens, such as one directory, file group, or batch of items per agent. If a Haiku pass fails its check or needs a judgment call, rerun it on Opus at `medium` instead of sending repair passes to Haiku.

Send **reviews to Sol at `xhigh`**. For a larger task, run one fresh review of the related change set once the implementation is done and verified; add a second only when another risk area would bloat that prompt. Do not start one reviewer per package or file, do not repeat completed checks, and skip the Sol review for small, reversible changes the root has already checked, except a PR under `orchestrate`, whose brief sets the review loop. When Sol is unavailable or its usage is exhausted, report that and run the review on a fresh Opus at `high`.

Use **Astra sparingly**. Consult it at most once or twice in a task, and only for a decision that is expensive to reverse or when the root is stuck after its own attempts. For an ordinary close call, ask a fresh read-only Opus at `high` instead. Do not consult Astra for routine choices with a conventional default.

A common split: the root decides the design (with an Astra second opinion only on a big decision), Opus implements at `medium` or `high`, Haiku handles any wide mechanical pass, the root verifies, and one fresh Sol `xhigh` review checks the result. No agent replaces the root's diagnosis, architecture, or final acceptance.

## Route inside one provider

- **Claude only:** the default routing with no Sol, Astra, or Grok. Reviews go to a fresh Opus at `high`; keep big design decisions in the root
- **OpenAI only:** Sol for implementation (bounded passes at `low` reasoning) and for reviews at `xhigh`, Astra for second opinions. Say that this draws on the single Codex plan

## Opus 5.5 effort levels

Use `medium` and `high` for Opus 5.5 (`medium` is the default). Never run Opus at `xhigh` unless the user asks for it, and never use `max`.

Effort controls how much the model verifies, tests edge cases, and uses its own judgment. It is not a general quality dial. Higher effort reduces failures from missed edge cases, untested bugs, and incomplete fixes. It does not fix a wrong approach or a misread requirement; fix the prompt, spec, or model choice instead.

| Effort   | Use for                                                                                                                                                                |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `medium` | Feature implementation with a clear spec, tests, migrations, fix passes, cleanups, and docs                                                                            |
| `high`   | Work where verification or edge cases matter: brownfield bug fixes, investigation and root-cause analysis, triage, verification, computer use, and Claude-only reviews |
| `xhigh`  | User-requested only. Hard problems with many hidden edge cases (storage engines, parsers, sanitizers, concurrency, performance) when `high` clearly falls short        |

Guidance for delegation:

- A detailed spec makes effort levels converge. With a precise prompt, `medium` implementation is usually enough; save higher effort for verification
- An agent you start has no user in the loop. When it must make judgment calls on its own, such as choosing between two valid readings of the data, `high` does that better than `low`
- Give the agent a way to check its work (tests, a reference implementation, a repro) before raising effort
- Pattern that works well: implement at `medium`, verify in the root or with a fresh Opus at `high`, then one Sol `xhigh` review of the change set
- If Opus 5.5 at `xhigh` hits the same problem twice, the approach is probably wrong; return the decision to the root, optionally with an Astra second opinion, instead of raising effort

## Sonnet 5.5 and Haiku 5.5 effort levels

Use Sonnet at `medium` for implementation and `high` for investigation and review; never `xhigh` or `max`. Use Haiku at `low` for lookups, inventories, and classifications and `medium` for mechanical edits; never `max`.

## Choose the runner

Pick the runner from the agent terms in your instructions:

- **In-session subagent** (Claude `Agent` tool, Codex native spawn, Antigravity `invoke_subagent`): only when the scope is narrow and the root checks and integrates the result in the same turn, such as a focused lookup or a small edit, or when non-overlapping owned scopes can run at the same time. Do not spawn when the child would reload the same large context, the scopes overlap, the current thread already has the needed files, or a nested agent would review or edit the same work
- **T3 subagent** (`delegate_task`, in a T3 Code thread): short work on any model, such as a lookup, review, quick edit, or check, that finishes in about an hour or less and waits on no long work. T3 shows it under the thread
- **Child thread** (`homebased t3 launch --child`, in a T3 Code thread): a phase, an experiment, a long run, or any agent work that waits on long work. Launch it only this way, never with `t3_thread_launch`. The `homebased` skill's T3 reference has the child-thread recipe
- **Worker** (a `homebased` agent task): outside T3, the default for implementation with verification, investigation, review, audits, research, and any fan-out; anywhere, for unattended headless agent work
- **External agents** (Codex CLI for Sol or Astra, Claude CLI from Codex): a worker, a T3 subagent, or a child thread, whatever the task size

When it is unclear whether a task is short, use a worker outside T3. In T3, use a child thread when it may wait on long work, and a T3 subagent otherwise.

Under [orchestrate](../orchestrate/SKILL.md), launch every implementation pass, PR or stacked-PR task, investigation with a deliverable, and async review or workstream that creates a branch or PR or may start its own agents as a child thread, however short. T3 subagents take only quick read-only leaf work there, such as a lookup or the Sol review an implementer child thread starts in its own review loop. Never run an implementer that starts its own review as a T3 subagent, so T3 subagents never nest.

The transport references below still give the model flags, permission rules, prompt contract, and evidence capture to put in the homebased spec.

## Fan out and report once

When work splits into many parallel agents, such as coverage slices, a race between identical briefs, or a batch of measurements, give the user one report instead of a stream of status updates:

1. Before launching, state the done condition and the report the fan-out must return. For a race, declare the selection rule up front: first pass, rank all, or best of.
2. Launch every agent at once. Each brief stands alone and names its slice, how to verify, and the exact commits and method when it measures. Each agent reports `PASS`, `ISSUES`, or `BLOCKED` with evidence, and lists every issue it can prove, not only the first.
3. When the user asks one coordinator to run the fan-out, such as an Opus `high` agent that starts Haiku subagents, that coordinator drains them and sends the single report. Grant it nested delegation in its brief.
4. Drop a result that lacks the commits or method its brief named and respawn that agent once. A second miss is a gap, and a gap is never a pass. If an agent drops out, continue without it and note it.
5. Report one compact table of results, one-line evidenced issues, gaps and dropouts, and the race rule when used. Do not paste raw agent output.

## Long work

No agent waits in the foreground for a long build, test suite, CI watch, benchmark, or training run. Waiting that way ties up its turn, and if the agent dies or is cancelled, everything it learned dies with it. The agent submits the command through `homebased` from its own session, so the events come back to it, and owns the wait itself. A thread waits only on its own tasks and jobs: the root never waits on another thread's jobs and never passes their events on. How an agent waits depends on its runner:

- **Child thread.** Long work, a task, job, or chain expected to run or queue for over 1 hour, belongs here.
  1. Submit it with `homebased task run` or `resource job submit`.
  2. Sleep on it: run `homebased wait --long <ids>` as an ordinary Bash command, not in the background and with no `t3_background_wait`, and end the turn. It exits at once and prints one line per target: `held`, `already_ended` (handle that final event if you have not), or `followed_to <continuation>`.
  3. The thread then wakes only on each target's final event, whose line lists the progress events held meanwhile under `held_events`, or on an alert. After an alert the hold stays: handle it and end the turn without starting another wait. The daemon compacts a sleeping thread while it is idle, so do not compact it first.
  4. Once the work is done, run `homebased thread report --summary "<report>" [--file report.md]` as the last step of the turn. It is refused while a task, job, T3 subagent, or child thread of its own still owes the child a result. homebased sends the report to the parent and settles the child once the turn ends.

  For a wait under an hour, a child thread can use the background wait that a T3 subagent uses.

- **T3 subagent on a Claude model.** It does no long work and starts no long wait. Under `orchestrate` it starts no wait at all and reports in the same turn. A T3 subagent that finds its work is long reports `blocked`, so the parent can hand the work to a child thread. For a shorter command it must not wait on in the foreground:
  1. Submit it from its own session with `homebased task run`.
  2. Start `homebased wait --next --final-only <ids>` as a background Bash command with `timeout: 7200000`, register it with `t3_background_wait`, and end the turn. `--final-only` still prints interim events but exits only when a target ends. A wait accepts only ids submitted from the same session on the same machine.
  3. When the wait exits, handle the events, and before ending that turn start the wait again for every id whose final event has not come yet.
  4. Report only a final state: done, failed, or blocked with a reason the root must act on. Never end a turn with only "still waiting".

  While a background wait is live, T3 counts the subagent as waiting and does not wake the parent. A turn that ends with no live wait and no final result wakes the parent for nothing. `homebased wait --long` cannot sleep here, because T3 reports the subagent to its parent when its turn ends; it waits up to 115 minutes instead and says that long work belongs in a child thread.

- **T3 subagent on a Codex or Antigravity model.** Neither can run a background command that wakes it via `t3_background_wait`, so every event would start a turn and wake the parent. Give Codex and Antigravity T3 subagents only work that finishes inside a turn, such as reviews or focused lookups, and send long work to a child thread.
- **Worker** (`HOMEBASED_TASK_ID` is set). Follow the homebased worker rules: submit the command, report `waiting --on <task-or-job-id>` with notes on what each outcome means and what to do next, and exit. `--on` takes ids of GPU queue jobs submitted from this machine as well as task ids, so park on the job itself instead of a placeholder task. Homebased starts the continuation on its own, and the root does nothing. `homebased wait --long` is refused in a worker. Do not write a `RESUME.md`.

Memory-heavy commands go through `homebased` too, even short ones: training, feature extraction, evals, embedding runs, corpus builds, and large downloads. No agent starts one from its own shell, a background Bash, `nohup`, or tmux. Command tasks share the daemon's cgroup, which carries a memory cap where the machine sets one (on `code`, see the `fleet` skill), and the kernel kills the largest task when they outgrow it. Work outside `homebased` has no cap: it can fill the machine, thrash swap until SSH stops answering, and get agents killed first. Keep each job's memory bounded, check `free -h` and running tasks before a large one, and do not stack large runs.

Briefs point to this section instead of restating it. [orchestrate](../orchestrate/references/briefs.md) has a brief template that does this.

## Transport references

Read [delegate-run.md](references/delegate-run.md) for the shared run directory, prompt contract, and postflight capture, then only the reference for the transport in use:

- [claude-cli.md](references/claude-cli.md): Claude CLI for Opus 5.5, Haiku 5.5, or Sonnet 5.5 with an explicit effort
- [codex-native.md](references/codex-native.md): Codex `collaboration.spawn_agent` for Sol reviews and Astra
- [codex-cli.md](references/codex-cli.md): `codex exec` for Sol reviews and Astra outside Codex
