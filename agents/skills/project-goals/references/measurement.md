# Define success

Start with the outcome for the people or systems the project serves. For each significant goal, include what a contributor needs to assess it.

- **Outcome** — what changes, for whom, and under which conditions. Translate a proposed feature into its intended effect only when supported by evidence.
- **Success criterion** — the agreed threshold, direction or observable pass condition. Include a deadline only when one exists. For qualitative goals, describe a scenario and the behavior that demonstrates success.
- **Measurement** — link the reproducible check or data source. Define the workload, population, units, time window and aggregation where relevant. For rates, define the full eligible denominator and treatment of failures, retries and missing observations.
- **Evidence** — distinguish a dated baseline from the latest comparable result. Include the revision or environment when it affects interpretation. Leave unknowns explicit. Never claim success from incomplete coverage or incompatible measurements.
- **Guardrails** — identify what must remain true while optimizing the result. Link relevant design constraints. Record agreed priorities when goals compete.

Add subsystem goals only where they help make a decision. Connect each to a project outcome, show how it contributes and give it a check of its own. Avoid deriving budgets by arbitrarily dividing an overall target. Passing a component benchmark cannot establish end-to-end success.

For example, a project might require 99% of valid imports to become searchable within one minute. Count every valid submission, including timeouts, once. Indexing latency can explain a miss, but measuring only completed indexing jobs hides failures before indexing begins.
