# How to run the work

Shorthands as in SKILL.md. Each repo sheet under `PW/ops/<repo>/hill-climb/` lists its build, bench, gate, scripts and rejected ideas.

1. Read [Be ambitious](ambition.md), [Every project](every-project.md) and [Kernels](kernels.md), then the tracks that fit in the [skill entry](../SKILL.md#pick-your-track).
2. Start the project's decision log before the first design choice: [references/recording.md](recording.md).
3. Speed work: open `PW/playbooks/gpu-hill-climb.md` and `PW/ops/<repo>/hill-climb/README.md` before the first change. nsys ranks the gaps; run ncu on each one you act on.
4. Delegating: fill `PW/playbooks/kernel-worker-brief-template.md` with the rules that apply, and name the ambitious design to build first.
5. Run all GPU work, including tests, nsys, ncu and compute-sanitizer, through the homebased GPU queue, and nothing else: hold the GPU only while it is actually computing. Build, compile, stage data, score and report outside the lease. Build first in a CPU `homebased task run` task (PTX, cubins, `cargo build`, test binaries with `cargo test --no-run`), then submit the GPU job with `resource job submit --after <task-id>` so its steps only run prebuilt binaries. A build inside a GPU job holds the GPU idle while other jobs wait; the queue refuses steps that are plainly builds and cancels or yields a job whose processes hold no CUDA context for 5 minutes. Label a job `preempt: yield` only when its step polls `HOMEBASED_YIELD_FILE`; otherwise use `wait`. Before queuing, on the CPU, import every module each benchmark venv loads and load every config the job reads through the job's own loader, with the arm's overrides and working directory (and give a config generated at run time the same check on its generator's output). A green job only means its wrapper exited 0: read each step's output for missing packages, a failed program under nsys, a test binary built without its `cuda` feature (check `--list`), or a tool printing usage. Stop a probe inside a step with `kill $!`; a `pkill -f` pattern in the step's own command line kills the step.
6. After each phase, revert, parked attempt or user correction, log the decision and record results as in [references/recording.md](recording.md).

If the trace shows that host work delays completion, use [cpu-perf](../../cpu-perf/SKILL.md) for that stage. Check the full pipeline again through the GPU queue. Use the [benchmark checklist](../../benchmark-checklist/SKILL.md) when auditing a performance claim.

A worker with a brief skips steps 1, 3 and 4 and reports decisions and rule candidates; the root records them.
