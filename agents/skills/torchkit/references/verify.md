# Verify

Check every project adopting `torchkit` with:
- Pure-Rust build & tests (`just pure-rust`): `env -u PYO3_PYTHON -u PYTHONHOME cargo build --all-targets && env -u PYO3_PYTHON -u PYTHONHOME cargo test`
- `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings`
- Scoped-`PYTHONHOME` CPU embedded-PyTorch test (`CUDA_VISIBLE_DEVICES=""`) proving train -> `RustStateSink` -> `CheckpointStore` -> `RustStateSource` -> bit-exact infer + mid-cycle resume
- Python checks (`just py-check`): `uvx ruff check python/` (with `ANN` / `ANN401`), `uvx ruff format --check python/`, `uvx ty check --python "$PYTHON_BIN" python/` (0 diagnostics, zero `typing.Any`, zero `# type: ignore` / `# pyright: ignore`), and `CUDA_VISIBLE_DEVICES="" PYTHONPATH=python "$PYTHON_BIN" -m pytest -q python/tests/`
- `torchkit-boundary check --root . --config torchkit-boundary.toml` clean with zero violations
