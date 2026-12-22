---
name: benchmark-checklist
description: On $benchmark-checklist or /benchmark-checklist, verify performance or evaluation results before reporting or using them.
disable-model-invocation: true
---

# Benchmark checklist

A run that went wrong still prints a plausible number. If you cannot say why the number is not twice as good, you do not know what you measured.

Write the claim in the words you would ship, read the measurement script, and check that the machine is idle. Then answer each question with evidence from a run, not from reading code:

1. **Why not double?** Name the limiter.
2. **Was it tuned?** Run every side as production does.
3. **Did it break limits?** Do the arithmetic.
4. **Did it error?** Count failures and check outputs.
5. **Does it reproduce?** Alternate at least five runs per side.
6. **Does it matter?** Measure end to end.
7. **Did it even happen?** Confirm the work ran inside the timed region.

Read [questions](references/questions.md) for how to answer them, [evaluation metrics](references/evaluation-metrics.md) for DER, WER or eval scores, and [report](references/report.md) before writing the verdict. For a quick ballpark the user asked for, one run is enough. Still check 4 and 7 and say it is one run. A choice between options is never a ballpark.

To optimize afterwards, use [cpu-perf](../cpu-perf/SKILL.md) or [gpu-perf](../gpu-perf/SKILL.md).
