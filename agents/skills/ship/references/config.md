# Change a repository's default

Edit [repos.toml](../repos.toml), then run `cmd ship plan --check`. It reads the table in `~/code/dotfiles`, so pass `--config agents/skills/ship/repos.toml` when you edited it in another checkout, such as a worktree. The resolver lives in the dotfiles `cmd` crate, at `cmd/src/cmd/ship/plan.rs`; after changing it, run `cargo test` in `cmd/`, which also validates the checked-in repos.toml. When `/ship` runs in a repository without an entry, ask for its steps and add the entry before running.
