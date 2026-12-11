# GPU work, shared files, and images

Run long commands as homebased tasks and all GPU work through the homebased resource queue, as the `homebased` skill says. Use [sessions.md](sessions.md) only for interactive sessions and hand-offs. Run short resource checks directly.

## GPU runs

Submit every GPU run through the resource queue, smoke tests included, such as an `nvidia-smi` check in the image before a long run. Build the image first as a CPU homebased task, and chain the GPU job on it with `homebased resource job submit --after <build-task-id>`, so the job does not hold the GPU during the build. Check active jobs, RAM, and disk space before a large run. GPU Docker workloads use `--gpus all`.

`forge` is bare metal with about 59.2 GiB of usable RAM, zswap (`zstd`, 20% pool) backed by an 8 GiB `/build/swapfile`, and an RTX 5090 (32 GB VRAM, 475 W enforced power limit) exposed via Homebased `gpu0`. Its `homebased.service` is capped at host RAM minus 5 GiB (~54.2 GiB) with 8 GiB of swap and a `hostctl`-managed 53 GiB Homebased admission bar, while `sshd`, `tailscaled`, `earlyoom`, and `hostctl-rescue.service` stay pinned in protected `rescue.slice` (`https://forge.camel-scylla.ts.net/rescue/`). Check live values with `free -h` and `systemctl --user show homebased.service -p MemoryMax -p MemoryCurrent`.

Docker containers on `forge` run outside `homebased.service`, so its cap does not reach them even when a Homebased task starts them. Cap each Docker job so one job cannot consume all host RAM and leave headroom for the kernel, SSH, and other work. Pass both flags and keep them equal so the container cannot fill host swap:

```bash
docker run --rm --gpus all \
    --memory=32g \
    --memory-swap=32g \
    my-project:<version>
```

If `--memory-swap` is omitted, Docker allows extra swap equal to `--memory`. That can stall SSH. Do not pass `--oom-kill-disable`. Lower `--memory` when `free -h` shows less headroom. A `nvidia-smi` smoke test does not need these flags.

Use a distinct run directory. Keep the configuration, source revision, image tag or ID, logs, and checkpoint path together. Report the run directory with the homebased task or job id and its log path. `homebased --json task show <task-id>` gives the path as `output_log`; for a queue job, take the run's task id from `homebased --json resource job show <job>`. Do not overwrite another run's checkpoints.

`forge` manages the NVIDIA driver and Docker setup via `~/code/homelab/hostctl/hosts/forge.toml`. For driver or Docker faults, consult `~/code/homelab/hostctl/` before changing setup. Do not change the host driver to fix an application dependency without that check.

## Shared storage

`forge` keeps active data and Docker stores on `/shared` (Lexar 2 TB `forge-bulk`) and build output, `kache`, swap, and scratch on `/build` (TEAM 4 TB `forge-build`). Read [storage.md](storage.md) for the layout and where to write new data.

Use an explicit transfer (`rsync` / `scp`) for Mac files between `main` and `forge`.

## Docker images

Use the `rb` skill before choosing an image build command. Build Linux/training images on `forge` from the required source revision. Load internal training images into the local daemon (`/shared/docker` and `/shared/containerd`). Publish public images to Docker Hub.

Use an immutable version tag or image ID for each training run, not only `latest`.

Use `docker system df` to check usage. Do not remove tagged training images that the user still needs.
