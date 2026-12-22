# Storage on forge

`forge` has three NVMe drives, managed via `~/code/homelab/hostctl/hosts/forge.toml`. Use all of them: each drive gets the kind of data it suits, and none is held in reserve. Data that cannot be regenerated needs a backup whichever drive holds it.

Heavy, constant writes, such as build output and swap, stay on `/build` and off the OS drive (`/`) so they do not add latency to the OS and agent state.

| Mount on `forge` | Drive (label / FS) | Holds | Lifecycle |
| --- | --- | --- | --- |
| `/build` | TEAMGROUP 4 TB (`forge-build`, XFS) | Cargo build directories, `kache` (`/build/kache`, 100 GiB cap), `/build/swapfile` (8 GiB), uv cache, Bazel output root, venvs, and large scratch work | Regenerable; clean freely, except `/build/keep` if present |
| `/shared` | Lexar 2 TB (`forge-bulk`, XFS) | Staging, preprocessing output, training runs in progress, Docker/containerd (`/shared/docker`, `/shared/containerd`), ClickHouse, and Slopstation data | Active data and service stores |
| `/`, `~` | Kingston FURY Renegade 2 TB (OS NVMe) | OS, home directory, source checkouts, toolchains, agent state | Keep small |

Write-triggered TRIM (`hostctl-trim.timer`) trims `/` and every managed mount after 256 GiB of writes to keep the DRAM-less `/build` NVMe fast.

## Where to write

- Write new datasets, preprocessing output, and training runs under `/shared`.
- Put large scratch work, extracted archives, and build output under `/build`.
- Keep large caches and downloads, such as model hubs or dataset mirrors, under `/shared` or `/build`, not in `~/.cache` or `~/code`. Put a cache on the same mount as the trees that hardlink from it: uv's cache is under `/build`, so create new venvs under `/build` too.
- Keep the Lexar (`/shared`) below about 70 percent full and the TEAM (`/build`) and Kingston (`/`) below about 80 percent.
- Check fill levels with `df -h / /shared /build`.

## Copies and duplicates

- Reflinks work only within one XFS mount. `cp -a --reflink=always` between `/shared` and `/build` fails by design; use it within one drive for large independent writable copies.
- Hard links cannot cross drives. Move hard-linked trees together, or the shared files become full copies. Check with `find TREE -type f -links +1`.
- Prefer `duperemove` over `fclones dedupe` when preserving existing hard-link groups.

## Cleanup

- `cln rust` removes Cargo build directories. Check `pgrep -af 'cargo|rustc'` first and skip build directories modified in the last few minutes; another agent may be building.
- Use `docker builder prune` and remove only superseded image tags. Never run `docker system prune --volumes`.
- Never clean `/build/keep` if present.
- Delete from `/shared` or `/build` only data that is backed up or reproducible. `/build` also holds venvs, downloads, and experiment runs that agents put there, not only build output.

## Reuse checkouts and caches

- Reuse the project's established checkout pattern and keep one writer per checkout. For long-lived agent slots such as `cove-wk1` through `cove-wk4`, use independent clones with private build and scratch directories. Use worktrees only where the project already prefers them.
- On `forge`, `/shared` and `/build` are XFS, so `cp -a --reflink=always -- SOURCE NEW_DESTINATION` works within one drive for large independent writable copies of fixtures, datasets, models, checkpoints, or SDKs.
- On `forge`, use the configured Cargo build directory and `kache` (`/build/kache`). Use a separate target directory for isolated concurrent work instead of cleaning a shared target directory while another build may run.
- Keep pnpm `packageImportMethod: auto`; it tries a CoW clone, then a hard link, and then a full copy. Use `kache` for Rust compilation when the project configures it.
