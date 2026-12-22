---
name: rust-crate-versions
description: Look up current crate versions on crates.io for new Rust projects, Cargo.toml dependencies, or version questions.
aliases:
  - rcv
  - crate-versions
---

# Rust crate versions

Never write crate versions from memory. Look them up before creating or editing `Cargo.toml` dependencies, updating them, or answering a version question:

```bash
cmd crate versions serde tokio clap color-eyre
```

This prints the latest non-yanked versions as TOML ready to paste, such as `serde = "1.0.210"`.

- `--format json` or `--format plain` changes the output.
- `--exact` pins versions, such as `serde = "=1.0.210"`.

Crates are fetched from crates.io in parallel. Errors go to stderr, and successful results still print, so check stderr for missing crates.
