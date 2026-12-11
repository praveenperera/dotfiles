---
name: fleet
description: Choose and use Praveen's Fleet machines (Mac mini, code.local, forge, ai5090.local, homelab) for remote agents, builds, and GPU work. Not for ordinary local coding.
---

# Fleet

Use the Mac mini to coordinate work. Use `code.local` or `forge` for remote development, image builds, training, and GPU workloads. Follow an explicit machine choice from the user, within the machine boundaries below.

## Machines

| Machine | Address / SSH user | Role |
| --- | --- | --- |
| Mac mini (`main`, via Tailscale) | Local macOS, `praveen` | Main workstation, local agents, and macOS work |
| `forge` (`forge.local`) | `192.168.1.30`, `praveen` | Bare-metal Ubuntu 26.04 RTX 5090 host (`hostctl`-managed); coding agents, compilation, Docker, training, and GPU workloads (`https://forge.camel-scylla.ts.net/`) |
| `ai5090.local` | `192.168.1.20`, `praveen` | Ubuntu Incus host; host administration and Homebased maintenance tasks only |
| `code.local` | `192.168.1.18`, `praveen` | Incus container on ai5090; coding agents, compilation, Android builds and emulator tests, AI development, image builds, training jobs, GPU workloads, datasets, and checkpoints |
| `server.local` | `192.168.1.50`, `root` | Separate Proxmox host for the service containers below |
| `media.local` | `192.168.1.11`, `root` | Plex, Jellyfin, downloads, media automation, and home dashboard |
| `bitcoin.local` | `192.168.1.10`, `root` | Bitcoin Knots, electrs, and mempool |
| `unifi.local` | `192.168.1.12`, `root` | UniFi Network and its database |
| `misc.local` | `192.168.1.14`, `root` | General services; currently a Docker registry |
| `lookout.local` | `192.168.1.15`, `root` | Dashboards and watchers: freezerwatch (freezer temperature alerts) |

These are configured roles and addresses, not proof that a machine is online. Confirm the current machine; do not assume the shell is on the Mac mini.

## Boundaries

- Keep `ai5090` small. Use it only for Incus, storage, NVIDIA driver work, recovery, and host maintenance. Claude Code and Codex run maintenance tasks on the host, and `fleet-update` keeps them and Grok Build current; do not use the host for coding work. Homebased runs on the host as a Fleet peer, so a host maintenance task can be submitted there; send coding, builds, and GPU jobs to `code`. Do not install Docker or language toolchains on the host. Do not use Nix.
- `code` is an Incus system container with its own nested Docker daemon and Docker/containerd stores. Never share `/var/lib/docker` or containerd stores.
- `code` uses the single RTX 5090 with 32 GB VRAM. Incus limits `code` to the host's RAM minus 6 GiB (about 55 GiB) and 28 GiB of swap, and sets no CPU or GPU limits. Cap nested Docker jobs with `--memory` and `--memory-swap` as in [compute.md](references/compute.md). Check active work before a large job; do not interrupt another job to make room.
- On `code`, run every long or memory-heavy job as a Homebased task: training, feature extraction, evals, embedding runs, corpus builds, and large downloads. Never start one from an agent shell, a background Bash, `nohup`, or tmux. All Homebased jobs share `homebased.service`, capped at the container's memory minus 8 GiB with 8 GiB of swap, so a job over the cap is OOM-killed there within seconds. Anything outside that cgroup has no cap: it can fill the container, thrash swap until ai5090 stops answering SSH, and the OOM killer then takes agents first, because T3 runs them at `oom_score_adj` 800. Keep each job's memory down instead of stacking large runs, and tell subagents, child threads, workers, and launched threads the same.
- On `forge` (bare-metal RTX 5090, 32 GB VRAM at 475 W power limit, ~59.2 GiB RAM), run every long or memory-heavy job as a Homebased task (`homebased.service` is capped at host RAM minus 5 GiB, ~54.2 GiB, with 8 GiB swap and a `hostctl`-managed 53 GiB Homebased admission bar) and send all GPU work through `forge`'s Homebased `gpu0` queue. Cap Docker runs with equal `--memory` and `--memory-swap`. `sshd`, `tailscaled`, `earlyoom`, and `hostctl-rescue.service` (`mlockall`) run inside protected `rescue.slice`, with a web rescue console at `https://forge.camel-scylla.ts.net/rescue/` (kill PIDs, reset `user-1000.slice`, graceful or SysRq reboot) and a 30s hardware watchdog. Use Homebased (iroh) or LAN SSH (`192.168.1.30`) from `code`; Tailscale SSH from `code` to `forge` is blocked by tailnet policy.
- Do not use service machines as coding workers. Coding or training does not authorize host reconfiguration, stack deployment, or container recreation.
- If the selected machine is unavailable, report the connection failure. Do not silently move the job elsewhere.

## Task instructions

- To run a coding agent on another machine as a T3 Code thread, use `homebased t3`: `homebased t3 launch` starts the thread there and `homebased t3 project` adds the project first when the machine lacks it.
- Run long commands, such as builds, test suites, and training, as homebased tasks, and send all GPU work through the homebased resource queue, as the `homebased` skill says. Use a named tmux session only for an interactive session or a hand-off to Praveen, and read [sessions.md](references/sessions.md) first. Run short, non-interactive checks and routine commands directly.
- For GPU work, shared files, and image builds, also read [compute.md](references/compute.md).
- Run build and test checks that need a slot of a kind, not a particular machine, on the homebased CI queue: `homebased ci run --class <rust|android|xcode|sim>` places each job on whichever machine has a free slot of the class (`homebased ci slots`). `code` offers `rust` and `android`, and `main` offers `rust` (1 slot, since it is the workstation), `xcode` and `sim`. `ai5090` offers none. For Cove's offloaded checks, run `~/code/offload/cove-ci-run <sha> [qa,clippy,test|android]`; `playbooks/cove-ci-offload.md` in private-workbench describes it.
- Android builds, unit tests, and instrumented tests on an emulator can run on `code`, which has the Android SDK, JDK 17, and `/dev/kvm`; see "Android toolchain in `code`" in `~/code/homelab/ai5090/README.md`. Start an emulator only inside a Homebased task, give concurrent runs different ports, and kill it when the task ends. iOS work and physical devices stay on the Mac mini.
- `ai5090` has three NVMe drives, and all three are for use: build output and scratch on `/build` (TEAM 4 TB), active work on `/shared` (Lexar), and finished data on `/data` (Kingston, which also holds `/` and `~`). For disk layout, where to put datasets, checkpoints, and build output, moving finished data, deduplication, or cleanup on `ai5090` and `code`, read [storage.md](references/storage.md).
- For compute administration, read `~/code/homelab/ai5090/README.md` and the relevant setup script in `ai5090/scripts/` (for `ai5090`/`code`), or `~/code/homelab/hostctl/` and `hostctl/hosts/forge.toml` (for `forge`). Do not rerun provisioning or `hostctl apply` for routine work. System telemetry lives at `https://forge.camel-scylla.ts.net/monitor/` and `/netdata/` on `forge`.
- For service administration, read the `praveenperera/homelab` repo (`~/code/homelab`): `README.md`, `main.tf`, `server/etc/avahi/hosts`, `stacks/<name>/`, or `justfile`. Service stacks use `/opt/stack` in their containers; `server.local` and its Proxmox service containers are managed there rather than as Homebased Fleet peers.
- For the home network itself (router, Wi-Fi access point and controller, IoT devices, and LAN diagnostics), read `~/code/private-workbench/ops/homelab/home-network.md`. It is private, so keep its details out of public repos.

## Extra compute beyond the Fleet

When a task needs more compute than these machines can give in time, rent it through these tools rather than ad hoc scripts. Every rental is billable: ask Praveen before creating one.

- CPU batch work (many independent jobs): homebased pools of temporary machines leased through cloudlease, on DigitalOcean, phoenixNAP, Latitude.sh, AWS Spot or GCP Compute Engine (Spot, On-Demand, and Flex-start, pinned to personal project `gen-lang-client-0828469940`). Each machine joins the Fleet and runs ordinary homebased jobs, and cloudlease enforces a hard deadline, an orphan sweep and spend caps. AWS Spot is usually cheapest for compute, with up to **1.1 TB/month** of free egress across the AWS Organization (100 GB direct + 1 TB pulled from same-region S3 through CloudFront Pay-As-You-Go; AWS is not in Cloudflare's Bandwidth Alliance). Read the `cloud-machines` skill to pick the provider and class.
- Container image builds: `rb` (rembuild), which leases its builders through cloudlease; see the `rb` skill.
- GPU work: the homebased GPU queue on `code` or `forge` first. Rented GPUs need Praveen's explicit go-ahead.
  - On trusted GCP hosts (pinned to personal project `gen-lang-client-0828469940`), cloudlease offers L4 GPU Spot and Flex-start classes (`gcp-l4-spot`, `gcp-l4-flex`); see the `cloud-machines` skill.
  - On untrusted rented hosts such as Vast.ai, use CloudDeck (`~/code/cloudeck` on the Mac mini), a Cloudflare Worker work queue whose workers get only a one-time, queue-scoped token. Never put such a host in the Fleet. CloudDeck has been idle since August 2026: its deploy is older than master and production lacks the managed-pool secrets, so plan a refresh before relying on it.
  - Serverless GPU containers on Modal or Beam go through ExecDeck (`~/code/execdeck` on the Mac mini).

## Storage reuse

- Reuse the project's established checkout pattern and keep one writer per checkout. For long-lived agent slots such as `cove-wk1` through `cove-wk4`, use independent clones with private build and scratch directories. Use worktrees only where the project already prefers them.
- On `code`, use `cp -a --reflink=always -- SOURCE NEW_DESTINATION` for large independent writable copies of fixtures, datasets, models, checkpoints, or SDKs. Run the copy inside the container, within one drive: active data under `/shared`, finished data under `/data`. See [storage.md](references/storage.md).
- On the Linux container `code`, use the configured Cargo target directory. Use a separate target directory for isolated concurrent work instead of cleaning a shared target directory while another build may run.
- Keep pnpm `packageImportMethod: auto`; it tries a CoW clone, then a hard link, and then a full copy. Use `kache` for Rust compilation when the project configures it.
- For managed storage, copy conditions, and optional Rust build seeds, read **Reflink workflows** in `ai5090/README.md`.

Locate the homelab checkout if it is elsewhere. Check current configuration and live state when a task depends on an address, driver, installed tool, or available resource. Do not read tokens, `.env` files, or Terraform state to discover machine roles.
