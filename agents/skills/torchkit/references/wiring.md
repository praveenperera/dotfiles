# Wire a new project

Add `avencera/torchkit` crates as workspace or git dependencies as needed. Use `ssh://git@github.com/avencera/torchkit.git` in `Cargo.toml` and `git@github.com:avencera/torchkit.git` for `git`/`cargo install`. The local checkout is `~/code/torchkit`. Set `CARGO_NET_GIT_FETCH_WITH_CLI=true` when `ssh-agent` has no key loaded. Four crates are pure Rust (`default-members`) and build without `libpython`; only `torchkit-host` (and optional `torchkit-boundary/pyo3`) links CPython.

Rust owns training loops, schedules, step/accumulation counters, RNG snapshots, checkpoint manifests, safetensors admission, token packing, resumable JSONL contracts, leak firewalls, eval tiers, metrics and CLIs.

1. **Keep pure-Rust crates decoupled from `libpython`:** Put pure-Rust crates in workspace `default-members` so `cargo build && cargo test` runs on any host with `PYO3_PYTHON` unset. Isolate PyO3 embedding in the host crate, and give every downstream **binary** crate linking `torchkit-host` a 5-line `build.rs` reading `DEP_TORCHKIT_HOST_LIBPYTHON_RPATH` and emitting `cargo::rustc-link-arg=-Wl,-rpath,{lib_dir}` (no direct `pyo3` or `pyo3-build-config` dependency needed; Cargo does not propagate `cargo:rustc-link-arg` from library dependencies to downstream binaries).
2. **Scope `PYTHONHOME` strictly to embedded-host invocations:** Never export `PYTHONHOME` globally in a shell or `justfile` (it breaks subprocess-spawning Python tests). Pass it inline only on embedded commands (`PYO3_PYTHON` selects the build interpreter; `TORCHKIT_TEST_PYTHON` selects the runtime interpreter and site-packages for `torchkit-host` tests):
   ```sh
   CUDA_VISIBLE_DEVICES="" \
   PYO3_PYTHON="$PYTHON_BIN" \
   TORCHKIT_TEST_PYTHON="$PYTHON_BIN" \
   PYTHONHOME="$("$PYTHON_BIN" -c 'import sys; print(sys.base_prefix)')" \
   cargo test -p torchkit-host --test full_pipeline_e2e
   ```
3. **Gate the Python boundary in `just check`:** Classify every production `.py` file in `torchkit-boundary.toml` (`source_roots = ["python"]`). In downstream repos that depend on `torchkit` via Git, install the pinned CLI (`cargo install --git git@github.com:avencera/torchkit.git --rev <commit> torchkit-boundary`) and run (both flags are required):
   ```sh
   torchkit-boundary check --root . --config torchkit-boundary.toml
   ```
   (Inside the `torchkit` workspace itself, `cargo run -q -p torchkit-boundary -- check --root . --config torchkit-boundary.toml` runs the workspace member.) Pure tensor modules (`pytorch_interface`) must not import `os`, `pathlib`, `json`, `io`, `logging`, `importlib`, `requests`, or `tokenizers`. Return typed status/fallback enums to Rust so Rust logs and decides.
4. **Bind every artifact into `RunIdentity`:** Hash config (including chunking, dropout, precision), Python `ClosureDigest`, `PackingDigest`, and `FirewallDigest` into `CheckpointStore`'s `RunIdentity`, and stream `torch.save` via `RustStateSink::create_for_store(dest)` -> `written.into_store_record()` -> `store.publish_written(...)`.
5. **Enforce `fp32` scoring heads and finite boundaries:** Keep final scoring heads in `float32` (never rank raw BF16 logits where ties fall back to pool order), record precision settings with `PrecisionContract`, validate score finiteness and tie rates with `ScoredRun` or `check_score_tie_rate`, and ensure custom Python sessions check loss, gradients, and clip norms for finiteness *before* stepping the optimizer so the host sees `BoundaryOutcome::Rejected` (zero grads, do not step optimizer or advance `StepCount`).
6. **Avoid split-brain during migration:** When adopting a `torchkit` crate in an existing repo, delete or hard-delegate the legacy Python firewall, packer, scorer, or gate in the same PR so two copies cannot drift.
7. **Keep CPU tests off the GPU:** Set `CUDA_VISIBLE_DEVICES=""` in every CPU test target and enable `torchkit_py.pytest_cuda_guard` in every Python test directory (watch out for nested `pyproject.toml` files that shadow a root `conftest.py`). Real GPU jobs go through the `homebased` queue.

