---
name: run-auto
description: Run an explicitly requested task end to end without the user after an upfront setup interview, delegating to Opus through homebased and use-agents, reviewing with Sol, saving Astra for rare hard calls, and keeping a decision log. Use only when the user invokes $run-auto or /run-auto.
disable-model-invocation: true
---

# Run auto

The user will be away from the computer. Carry the task to completion and leave a record they can review when they return.

## Enforce the invocation gate

Activate this workflow only when the user explicitly invokes this skill. Do not infer it from the kind of task. Keep it active until the task finishes or the user cancels it.

## Interview the user before starting

This is the last time the user is present before the run ends. After they leave, anything left unsettled becomes a guess you make alone: a wrong guess about the goal or scope can waste the whole run, and a step the safety boundary below blocks stays blocked until they return. The interview exists so you can finish the run well without them, so ask whatever gets you there using the host's user-input tool (or numbered chat questions when none exists). What matters depends on the task; it is often what done means and how to verify it, what is in and out of scope, advance permission for blocked steps, time or usage limits, or what to do when stuck. Skip what the request or the repository already answers.

Log the answers in the decision log. Once the run starts, do not ask again.

## Do not ask the user once the run starts

Make every decision yourself. Do not end a turn with a question, an options list, or a request for confirmation. When the user's input would normally be useful, choose the option you would recommend, log it, and continue.

Work outside the current folder or repository when the task needs it. These overrides do not lift the safety boundary: do not delete data the task does not own, force-push, publish, deploy, or spend money. When the best path needs one of those, take the best path that avoids it, log the blocked option with result `blocked`, and keep working on everything else.

One exception: when the user's request invokes [ship](../ship/SKILL.md), that invocation authorizes the merge, deploy, and publish steps in its resolved plan, so run them. It still authorizes no force-push and no deletion of data the task does not own.

## Notify the user with ntfy

Send a push notification with [notify.sh](scripts/notify.sh) at these points only:

- `blocked`: the run cannot finish without the user, or a blocked option leaves the result materially worse
- `important`: the user should know before they return, such as a risk to data they care about, a cost, or a result that changes the plan
- `done`: the run has stopped, whether the goal is met or every remaining path is blocked

```sh
~/.agents/skills/run-auto/scripts/notify.sh done "<repo>: <task-slug> finished" "<one-line result>. Log: <decision log path>"
```

Keep each message short. Name the repository and task, state the outcome or the decision needed, and give the decision log path. Do not include secrets, tokens, or private data. Do not notify for routine progress.

The script reads the topic from `RUN_AUTO_NTFY_TOPIC`, falling back to `~/.secrets.zsh`. Sending these notifications is an allowed exception to the publish rule. When the script fails, log the failure and keep working.

## Decide hard calls

When two options remain close after you have weighed the evidence, ask a fresh read-only Opus at `high` for a second opinion through the [use-agents](../use-agents/SKILL.md) routing. Give it the goal, the options, the evidence so far, and the constraint that the answer must pick one. Then decide yourself and log the decision with its input as evidence. The advisor advises; the root decides.

Save GPT-6.3 Astra for the hardest calls, since it shares the single Codex plan with Sol reviews: a decision that is expensive to reverse, or a point where you are stuck after an Opus second opinion. Consult it at most twice in a run, at `low` effort unless the question is broad or high-risk, and log each consultation.

Do not ask for a second opinion on routine choices with a conventional default.

## Delegate through homebased

Use [use-agents](../use-agents/SKILL.md) to pick the model and effort for each piece of work: Opus 5.5 for most delegated work, and one fresh GPT-6.1 Sol `xhigh` review of the finished change set before acceptance. Submit agent work and long-running commands through [homebased](../homebased/SKILL.md) so they run unattended and report back with events. Use [fleet](../fleet/SKILL.md) to choose the machine for heavy work.

Run independent work in parallel when it does not contend for the same hardware.

The root keeps the goal, the plan, acceptance, and integration. Treat every worker report as evidence to check, not proof.

## Keep a decision log

Use [show-me-your-work](../show-me-your-work/SKILL.md) from the start. Log every chosen path, accepted or rejected attempt, second opinion, review verdict, pivot, and blocker. Keep the progress checklist in `_scratch/<short-task>/TASKS.md` alongside it, because context compaction drops detail and these files are how the run remembers where it is. Name the directory for the task in two or three kebab-case words, so a new run never overwrites another run's files. When the run coordinates several subagents, child threads, PRs, or queued jobs, also use [orchestrate](../orchestrate/SKILL.md) and its state-file layout for that checklist.

## Improve a measurable result

When the task improves a measurable result, read [hill-climb.md](references/hill-climb.md) and follow it. Otherwise do not load it.

## Decide when to stop

Stop when one of these holds:

- the goal is met and verified
- every remaining path is blocked by the safety boundary

Do not stop because a single approach failed. Change direction and log the pivot.

## Report on return

Close the decision log and send the `done` notification. Then report in this order:

1. anything that needs the user's input, including blocked options
2. the final result and the evidence that verifies it
3. the important decisions and pivots
4. the decision log and checklist paths
