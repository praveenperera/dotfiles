# Gather decisive evidence

Start with the cheapest reliable check that could disprove the claim. Reuse existing evidence when it covers the same question and conditions. Check original sources for applicability. Distinguish published claims, local observations and inference.

For an empirical question, run the smallest informative comparison within scope. Choose a method that fits the claim.

- **Correctness** — reproduce a concrete failure, check against an independent expected result, then exercise a case that should remain unchanged.
- **Performance** — compare equivalent work and outputs on the same workload and environment. Control warm-up and run order, repeat noisy measurements, and report variation alongside effect size. Check the end-to-end outcome before generalizing from a component.
- **Product behavior** — define the eligible population and observable outcome. Account for selection effects, missing observations and competing explanations. A usability hypothesis needs evidence from users or their behavior.
- **Architecture** — exercise a representative change or failure with a bounded prototype. Compare concrete consequences such as affected callers, migration effort and failure recovery. Label projected costs separately.

Keep experiments isolated and reversible. Follow project tooling and resource rules. Keep the existing implementation intact unless changes were requested. If a check is blocked, complete independent checks and identify the exact evidence still missing.
