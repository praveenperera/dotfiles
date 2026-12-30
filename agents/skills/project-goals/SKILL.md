---
name: project-goals
description: Create, maintain, or audit GOALS.md with measurable project and subsystem outcomes only when explicitly invoked.
disable-model-invocation: true
---

# Project goals

Help contributors decide whether a change moves the project toward success and how to prove it.

## Choose the scope

- With no arguments, create or refresh GOALS.md at the project root. Honor an explicit target. In a monorepo, use the owning project's scope and check parent goals. For an audit or question, report findings without editing.
- Read local instructions, existing goals, README, DESIGN.md and relevant decision records. Trace important outcomes to their tests, benchmarks, dashboards or research. If another document owns the goals, maintain a single source of truth and link to it from GOALS.md. Preserve unrelated content.
- Use the user's decisions and adopted project commitments. A benchmark result describes current performance. A test threshold may only prevent regressions. Neither alone establishes a desired outcome. Keep proposed targets and priorities separate from commitments.
- If no outcome is established, ask which concrete result matters most, using options grounded in the project. If only a target or measurement is missing, record the established goal and the gap, then continue.

## Define success

Start with the outcome for the people or systems the project serves. For each significant goal, include what a contributor needs to assess it.

- **Outcome** — what changes, for whom, and under which conditions. Translate a proposed feature into its intended effect only when supported by evidence.
- **Success criterion** — the agreed threshold, direction or observable pass condition. Include a deadline only when one exists. For qualitative goals, describe a scenario and the behavior that demonstrates success.
- **Measurement** — link the reproducible check or data source. Define the workload, population, units, time window and aggregation where relevant. For rates, define the full eligible denominator and treatment of failures, retries and missing observations.
- **Evidence** — distinguish a dated baseline from the latest comparable result. Include the revision or environment when it affects interpretation. Leave unknowns explicit. Never claim success from incomplete coverage or incompatible measurements.
- **Guardrails** — identify what must remain true while optimizing the result. Link relevant design constraints. Record agreed priorities when goals compete.

Add subsystem goals only where they help make a decision. Connect each to a project outcome, show how it contributes and give it a check of its own. Avoid deriving budgets by arbitrarily dividing an overall target. Passing a component benchmark cannot establish end-to-end success.

For example, a project might require 99% of valid imports to become searchable within one minute. Count every valid submission, including timeouts, once. Indexing latency can explain a miss, but measuring only completed indexing jobs hides failures before indexing begins.

## Maintain and audit

- On updates, reconcile affected parent and subsystem goals. Preserve unrelated decisions and historical baselines. Change a target only when a new decision supersedes it. A missed target is evidence to report.
- Check whether another contributor could reproduce the verdict and whether a metric could improve while the intended outcome worsens. Flag missing checks, conflicting goals and misleading proxies. Leave implementation and unrelated experiments outside the edit.
- Verify references and review the diff. Leave an accurate guide unchanged when there is no new evidence. Report changed goals, what can be measured now and any decisions still needed.
