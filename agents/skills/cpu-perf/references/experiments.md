# Run and record an optimization study

## Set the scope

Read the project's existing findings and rejected changes. Fix the reference revision, inputs, output rules, hardware, resource limits, user-visible target and time available. If several baselines matter, include both the deployed default and the best working alternative. Use the [algorithm guide](algorithms.md) to rank ideas by potential elapsed time saved, cost and uncertainty. A large gap across several functions can justify one redesign before several small changes.

For one quick comparison, record the result directly. For repeated experiments, use `_scratch/<task>/LOG.md` for the working notes. Keep reusable commands and runbooks under `~/code/private-workbench`. Summarize durable findings with evidence in the relevant topic under `~/code/research`. Do not depend on temporary profiles for the only copy of a conclusion.

## Make one prediction per experiment

Before editing, name which work should disappear, the expected change in a counter or profile and the largest plausible improvement in the whole workload. For example, resolving a lookup once per snapshot should remove per-request reads. Count the reads during snapshot construction too.

1. Change one cause. Test the smallest representative case that can refute the prediction. Distinguish a diagnostic that skips work from a complete implementation.
2. Check the output and measure the whole workload. Collect a separate profile with the same boundaries. Compare absolute CPU time or work per item as well as sample shares. A percentage can rise when unrelated work disappears.
3. If the predicted work remains, check the binary, dispatch and chosen path. If it disappears without a speedup, look for overlap, a new bottleneck or increased setup cost. If the program speeds up for another reason, verify the cause before generalizing.
4. Confirm promising results on the original input distribution and the final build using [paired measurements](measurement.md). Compare against the last accepted version and the original baseline. Preserve a recoverable revision for each accepted state.

Record each decision in a compact entry.

```text
Workload and reference | input, revision, host, command, process boundary
Prediction             | work removed, expected counter change, maximum saving
Change                 | candidate revision and one design difference
Evidence               | paired result, uncertainty, checks, peak memory, profile change
Decision               | keep, reject or inconclusive, with reason and applicable cases
Next                   | remaining limit or evidence that would reopen the question
```

## When work is shared

Give each worker a separate hypothesis and the same reference, input, build settings, correctness check and reporting format. Specify allowed changes, what would disprove the idea, when to stop and where results go. Separate development from timed comparisons. Run timing jobs one at a time on the target machine. Use homebased for long jobs and the GPU queue for any GPU work.

The owner verifies the final comparison and records rejected ideas with their scope. Recheck combined changes against the original baseline because savings can overlap. Stop when the target is reached, measured limits rule out useful remaining gains, or the agreed budget ends. Record what remains uncertain. Reopen a rejected approach when the workload, evidence or limiting resource changes.
