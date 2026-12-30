---
name: empirical-research
description: Evaluate a proposal against project principles and goals using reproducible evidence. Run only when explicitly invoked.
disable-model-invocation: true
---

# Empirical research

Help the user decide whether to adopt, revise or reject an idea. If the evidence cannot distinguish the options, say what would settle the question.

## Frame the decision

- Use the requested question or the concrete proposal under discussion. If neither is clear, ask which decision the research should inform. For a plan or evidence review only, respect that scope.
- Read applicable project instructions, DESIGN.md, GOALS.md and relevant prior findings. Follow references to the actual checks and data. If a guide is missing, use established commitments and identify assumptions. Do not launch other explicit-only skills or create their documents.
- State the current approach, the proposed change and the strongest plausible alternative. Identify the outcome that matters, who benefits, and the constraints that must hold. If an option violates a settled invariant, explain the conflict and evaluate a compatible variant when useful.
- Before seeing results, name the observation that would change the recommendation. Use an agreed threshold where available. Without one, report the measured trade-off and make any value judgment explicit. Separate exploratory findings from tests of the original prediction.

## Gather decisive evidence

Start with the cheapest reliable check that could disprove the claim. Reuse existing evidence when it covers the same question and conditions. Check original sources for applicability. Distinguish published claims, local observations and inference.

For an empirical question, run the smallest informative comparison within scope. Choose a method that fits the claim.

- **Correctness** — reproduce a concrete failure, check against an independent expected result, then exercise a case that should remain unchanged.
- **Performance** — compare equivalent work and outputs on the same workload and environment. Control warm-up and run order, repeat noisy measurements, and report variation alongside effect size. Check the end-to-end outcome before generalizing from a component.
- **Product behavior** — define the eligible population and observable outcome. Account for selection effects, missing observations and competing explanations. A usability hypothesis needs evidence from users or their behavior.
- **Architecture** — exercise a representative change or failure with a bounded prototype. Compare concrete consequences such as affected callers, migration effort and failure recovery. Label projected costs separately.

Keep experiments isolated and reversible. Follow project tooling and resource rules. Keep the existing implementation intact unless changes were requested. If a check is blocked, complete independent checks and identify the exact evidence still missing.

## Interpret and report

- Verify comparable inputs, full denominators and guardrails before declaring a winner. Count failures and timeouts. If observations are missing, report coverage and limit the conclusion. Never turn an unrun check into a pass or an inconclusive comparison into equivalence.
- Investigate surprising results with a targeted countercheck. Stop when the decision is supported or further work within scope cannot resolve it.
- Lead with the recommendation and the evidence that drives it. Show baseline and candidate results with units, sample sizes and uncertainty where relevant. Explain which goal improves, what it costs and what could reverse the decision.
- Include enough information to reproduce the decisive check, such as source links, revisions, workload, environment and command. Follow local conventions for durable findings and raw artifacts. Leave project principles, goals and implementation unchanged unless the user asked to update them.
