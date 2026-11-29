---
name: torchkit
description: Build or migrate ML training, inference hosting, tokenization, packing, and evaluation projects in Rust using avencera/torchkit with PyTorch embedded behind a checked minimal Python boundary. Use when starting a new ML/training/eval project, writing or reviewing a PyTorch training/scoring loop, or replacing Python ML glue with Rust.
---

# torchkit

Default to `avencera/torchkit` (`ssh://git@github.com/avencera/torchkit.git` in `Cargo.toml`, `git@github.com:avencera/torchkit.git` for `git`/`cargo install`, local checkout `~/code/torchkit`; set `CARGO_NET_GIT_FETCH_WITH_CLI=true` when `ssh-agent` has no key loaded) for new ML training, inference hosting, token packing, leak firewalls, and evaluation pipelines.

**Rule: Rust owns the process. Python does pure tensor math only.**

Python stays behind a mechanically checked boundary (`forward`, `loss`, `backward`, optimizer step, `fp32` scoring heads, and `torch.save`/`torch.load` through Rust streams). Everything around the tensors—training loops, schedules, step/accumulation counters, RNG snapshots, checkpoint manifests, safetensors admission, token packing, resumable JSONL contracts, leak firewalls, eval tiers, metrics, and CLIs—lives in typed Rust.

## Choose the crates

Add `avencera/torchkit` crates as workspace or git dependencies as needed. Four crates are pure Rust (`default-members`) and build without `libpython`; only `torchkit-host` (and optional `torchkit-boundary/pyo3`) links CPython.

| Crate | Links Python | Owns |
| --- | --- | --- |
| `torchkit-state` | no | `StepBudget` (`NonZero` accumulation & steps), `MicroBatchCounter` (`StepAction::Accumulate` / `OptimizerBoundary`), `LrSchedule` / `ParamGroupSchedules` indexed by `StepCount`, strict typed RNG states (`TorchCpuRngState` 5056 B, `PythonRngState` MT19937 624 words + pos `<= 624`, `CudaRngState` 16 B + canonical `GPU-…` / `MIG-…` `DeviceUuid` normalizing bare PyTorch UUIDs to `GPU-…` with `raw_uuid()` for bare hex), `CheckpointStore` (exclusive `.torchkit-store.lock`, atomic staging rename + dir fsync, schema-first manifest parsing, per-open instance-bound `TensorDestination` + `TensorStateWriter` producing private-constructor `WrittenTensorState`), `Sha256Digest` / `Sha256Stream` |
| `torchkit-boundary` | optional (`pyo3`) | `torchkit-boundary check` token-based source import and construct checker (`pytorch_interface`, `evaluation_interface`, `pinned_tool`, `migration_debt`) refusing 57 default host/data imports (incl. `datasets`, `huggingface_hub`, `pandas`, `polars`, `pyarrow`; use `extra_forbidden_imports` for `transformers`/`peft`/`numpy` where unused) with CPython package precedence + NFKC identifier folding + raw-spelling keywords and separate train/eval `ClosureDigest`s (cannot detect host I/O through injected objects or string-based attribute lookup); optional `pyo3` feature provides a lock-free per-PID Rayon pool that protects only its own pool state across `fork()` (other Rust locks can still hang a forked child, so use `spawn`, `forkserver`, or `num_workers=0` when the parent runs Rust threads) |
| `torchkit-pack` | no | HF `tokenizers` 0.22 (`fancy-regex` for Qwen lookahead regexes) with native truncation/padding switched off at construction, refusing empty vocab, non-zero BPE dropout, duplicate token IDs, non-finite Unigram scores, and off-vocab `min_score`; `Packer` + `PackingConfig` + `PackingDigest` stamped onto `PackedSequence` and verified in `Packer::batch`; protected query prefix/suffix, UTF-8-safe head+tail body cuts, balanced multi-segment budgets with exact `used`/`total` counts, explicit `PadSide::{Left, Right}`, text budgets (`Clipped`, `Listed<T>`, `Keyed<K, V>`) |
| `torchkit-eval` | no | Compile-time eval tiers (`TuningGate` accepts `TuningSet` / `DevOodSet`; `SealedOodSet` is a compile error; tuning selection finishes before any dev OOD callback), canonical file-backed `Firewall` (immune to `chdir`, refuses torn lock files without trailing `\n`, `ArticleId` normalization including NCBI and Europe PMC `MED`/`PMC` URLs, `AliasTable`, `JsonRecord::from_json_str` / `from_json_slice` rejecting duplicate JSON keys, numeric PMCID field handling + ambiguous field dual-check, deterministic `FirewallDigest`), full-denominator ranking metrics (`MRR@k`, `Recall@k`, `NDCG@k`, rank-preserving duplicates, `Grading::Ungraded`), exact order-independent Kulisch superaccumulator calibration means, `ScoredRun` finite + tie-rate reporting, strict JSONL prediction loaders, WHATWG `url::Url` open-weight endpoint base-URL guard (HTTP clients must disable redirects or check every redirect target) |
| `torchkit-host` | yes | Embedded CPython via PyO3 (`build.rs` libpython rpath), strict `PYTHONHOME == sys.base_prefix` & pre-init linked-version check, GIL-safe `EmbeddedHost::init`, fixed-shape `TrainingSession`/`InferenceSession` (`f32`) AND variable-seqlen `TokenTrainingSession`/`TokenInferenceSession` (`PackedBatch` `int64`/`uint8`, `TokenSessionConfig` with optional `max_seq_len`, `TokenTargets::{None, PerToken, PerRowClass, PerRowFloat}`, positive `loss_weight`, `eval_loss`, `evaluate`/`forward`), `&mut self` exclusive steps, `RustStateSink::create_for_store` (wrapping `TensorStateWriter`) / `WrittenState::into_store_record` + positional-read `RustStateSource`, `torch>=2.6.0` final-release check (GHSA-53q9-r3pm-6pq6), pure-Rust safetensors admission, `PrecisionContract` + `check_score_tie_rate`, exclusive-locked symlink-safe `ResumableJsonl` (also rejects multiple hard links on Unix) |
| `python/torchkit_py` | — | Thin pure-tensor-math Python package (`torch>=2.6.0` final): fixed-shape and variable-seqlen token session protocols + reference sessions (`PackedTokenBatch`, `TokenBatch`, `SimpleTokenTrainingSession` with `causal_lm`/`cross_entropy`/`mse`/`bce_with_logits`/`listwise` and weighted accumulation, `SimpleTokenInferenceSession`), public session helpers (`capture_rng_state`, `restore_rng_state`, `seed_everything`, `safe_torch_load`, `validate_optimizer_state`, `snapshot_state_dict`), `model.eval()` + `torch.inference_mode()` + `float32` output contract, atomic rollback on corrupt checkpoint load, shared-parameter alias validation, Adam/AdamW param-dtype-matched finite & non-negative squared-moment buffers + complex support + float32/float64 non-negative integer `step`, `_extra_state` support, per-device CUDA RNG, `fp32` head / LoRA-merge / weight-soup helpers (disabling both `torch.autocast` and CUDA TF32 matmul inside the helper and restoring the caller's setting), opt-in `pytest_cuda_guard` |

## Wiring a new project

1. **Keep pure-Rust crates decoupled from `libpython`:** Put pure-Rust crates in workspace `default-members` so `cargo build && cargo test` runs on any host with `PYO3_PYTHON` unset. Isolate PyO3 embedding in the host crate, and give every downstream **binary** crate linking `torchkit-host` its own `build.rs` calling `pyo3_build_config::add_libpython_rpath_link_args()` (Cargo does not propagate `cargo:rustc-link-arg` from library dependencies to downstream binaries).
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

## Verify

Check every project adopting `torchkit` with:
- Pure-Rust build & tests (`just pure-rust`): `env -u PYO3_PYTHON -u PYTHONHOME cargo build --all-targets && env -u PYO3_PYTHON -u PYTHONHOME cargo test`
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`
- Scoped-`PYTHONHOME` CPU embedded-PyTorch test (`CUDA_VISIBLE_DEVICES=""`) proving train -> `RustStateSink` -> `CheckpointStore` -> `RustStateSource` -> bit-exact infer + mid-cycle resume
- Python checks (`just py-check`): `uvx ruff check python/`, `uvx ruff format --check python/`, `uvx pyright --project python --pythonpath "$PYTHON_BIN"`, and `CUDA_VISIBLE_DEVICES="" PYTHONPATH=python "$PYTHON_BIN" -m pytest -q python/tests/`
- `torchkit-boundary check --root . --config torchkit-boundary.toml` clean with zero violations
