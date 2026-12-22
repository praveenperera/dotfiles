# Kernels: cuda-oxide, shipped as PTX

Write every custom CUDA kernel in Rust with cuda-oxide, not CUDA C++, Triton or NVRTC strings. The exceptions are vendor libraries and kernels contributed into a C++ project's own tree (an ONNX Runtime CUDA EP kernel). cuTile Rust needs a CUDA toolkit at run time, so it can't ship toolkit-free.

- Take cuda-oxide from `NVIDIA/cuda-rust` `main` at `f35d6ccc2`, never crates.io (`cuda-oxide` there is an unrelated host wrapper), a release tag (v0.2.1 lacks warp tensor-core instructions) or a fork, with the toolchain its `rust-toolchain.toml` pins (stable 1.99.1). Record the rev in the kernel crate's `Cargo.toml` and `Cargo.lock`, and install cargo-oxide at the same commit under a project-owned `CARGO_HOME`. New kernel crates start at this pin; an existing crate keeps its own pin (inkrs: `8d8254869`) until it moves in its own change, as in [references/cuda-oxide.md](cuda-oxide.md) "Setup".
- Kernels live in a standalone crate outside the workspace, with its own `rust-toolchain.toml`. Its build script compiles it to PTX (and cubins where they pay). The build needs no GPU, so run it, like every `cargo build`, `cargo oxide`, `build-ptx.sh`, `nvcc` or `ptxas` step, as a CPU `homebased task run` task, never in the GPU queue.
- Commit the PTX and embed it with `include_str!` (`include_bytes!` for cubins); split per-tier crates past the crates.io limit.
- The host loads the PTX through the driver at run time (cudarc with dynamic loading), so users need no toolkit or GPU to build.
- CI checks the committed PTX against hashes of every input (kernel sources, cuda-oxide rev, toolchain, toolkit). Hash rustfmt-normalized, comment-stripped sources so a comment edit doesn't mark the PTX stale, and have the check name the input that changed.
- Mark committed PTX, ptxas logs and the hash manifest `binary` in `.gitattributes`, so git never merges them silently: after a merge, rebuild and diff against each parent.

Read [references/cuda-oxide.md](cuda-oxide.md) before writing or porting a kernel. Don't edit it during a task; log new traps and unexplained slowdowns in the decision log with a `gotcha` Skill line. Compare builds with [scripts/sass_mix.sh](../scripts/sass_mix.sh) and [scripts/nsys_kernel_diff.py](../scripts/nsys_kernel_diff.py).

On Apple GPUs, read [references/apple.md](apple.md) instead of this file: kernels are MSL, and nsys, ncu and compute-sanitizer don't apply.
