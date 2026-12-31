---
name: gpu-perf
description: "Workflow and benchmarks for CUDA/Metal kernels, GPU pipeline speed climbs, native runtimes, nsys/ncu profiling, and LLM server tuning (not plain training jobs)."
---

# GPU performance

`PW` = `~/code/private-workbench/`, which holds the hill-climb playbook, worker brief template and one sheet per repo.

1. Read [workflow](references/workflow.md) before planning or queuing. Workers with a brief skip its steps 1, 3 and 4.
2. Start the [decision log](references/recording.md) before the first design choice.
3. Read [Be ambitious](references/ambition.md) and [Every project](references/every-project.md) before choosing a design.
4. For CUDA kernels, read [Kernels](references/kernels.md), then [cuda-oxide](references/cuda-oxide.md). Always try `#[verify(...)]`. Prototypes may defer [external proofs](references/cuda-oxide.md#formal-verification). Before shipping, prove any significant correctness properties left uncovered and explain remaining gaps. On Apple GPUs, read [apple](references/apple.md) instead.

Run all GPU work, including tests and profilers, through the homebased GPU queue. Build, stage data and score outside the lease. Gate accuracy against an audited reference and measure end-to-end payoff. Use [cpu-perf](../cpu-perf/SKILL.md) when host work is the limit and the [benchmark checklist](../benchmark-checklist/SKILL.md) to audit claims.

## Pick your track

| Work | Read |
| --- | --- |
| A. Speed climb on kernels or a pipeline | [track A](references/track-a-speed-climb.md) |
| B. Replace cuDNN or cuBLAS layers | [track B](references/track-b-library-layers.md) |
| C. Port a model off PyTorch or ONNX Runtime | [track C](references/track-c-native-runtime.md) |
| D. Ship PTX tiers, crates or wheels | [track D](references/track-d-ship.md) |
| E. Several architectures or rented boxes | [track E](references/track-e-many-gpus.md) |
| F. Run workers, advisors or reviewers | [track F](references/track-f-agents.md) |
| G. Tune an LLM server | [track G](references/track-g-llm-serving.md) |
