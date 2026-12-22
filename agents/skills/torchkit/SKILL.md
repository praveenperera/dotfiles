---
name: torchkit
description: Build or migrate ML projects with avencera/torchkit in Rust, keeping PyTorch behind a checked Python boundary. Use for training, inference hosting, tokenization, packing, evaluation, writing or reviewing PyTorch training or scoring loops, and replacing Python glue with Rust.
---

# torchkit

Default to `avencera/torchkit` for new ML training, inference hosting, packing, leak firewalls and evaluation (local checkout `~/code/torchkit`).

**Rule: Rust owns the process. Python does pure tensor math only.** Loops, schedules, checkpoints, packing, data contracts, metrics and CLIs live in typed Rust. Python keeps `forward`, `loss`, `backward`, the optimizer step, `fp32` scoring heads and `torch.save`/`torch.load` through Rust streams.

| Task | Read |
| --- | --- |
| New project, migration, dependencies, `PYTHONHOME` or run identity | [wiring](references/wiring.md) |
| Any Python kept, including tests | [Python rules](references/python-rules.md) |
| Steps, schedules, RNG or checkpoints | [state](references/state.md) |
| Import checker or fork safety | [boundary](references/boundary.md) |
| Tokenization, chat templates or packing | [pack](references/pack.md) |
| Eval tiers, firewalls or metrics | [eval](references/eval.md) |
| Embedded PyTorch sessions or safetensors | [host](references/host.md) |
| Tensor helpers in `torchkit_py` | [python](references/python.md) |

Only `torchkit-host` (and optional `torchkit-boundary/pyo3`) links CPython. Keep CPU tests off the GPU and send real GPU jobs through `homebased`. Finish with [verify](references/verify.md).
