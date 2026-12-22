# Rules for the Python we keep

These apply to tests and fixtures too.

- Type-check with `ty` (`uvx ty check`, 0 diagnostics) and configure `[tool.ty]` in `pyproject.toml`.
- Zero `typing.Any` and zero `# type: ignore` / `# pyright: ignore` suppressions: use `Protocol`, `TypedDict`, concrete library/tensor types, and edge boundary parsers instead.
- Enable Ruff `ANN` (which includes `ANN401`, forbidding `Any` in signatures) and `ruff format` in `pyproject.toml`.
