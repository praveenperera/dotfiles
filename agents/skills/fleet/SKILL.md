---
name: fleet
description: Choose and use Praveen's Fleet machines (Mac mini, forge, homelab) for remote agents, builds, and GPU work. Not for ordinary local coding.
---

# Fleet

Coordinate from the Mac mini (`main`). Use `forge` for Linux development, Rust and image builds, training and GPU work. iOS work and physical devices stay on the Mac mini. Follow an explicit machine choice within these limits.

- Confirm the current machine. If the chosen one is unavailable, report it and do not move the job.
- Submit long or memory-heavy work as homebased tasks and all GPU work through the `gpu0` queue, never from an agent shell, `nohup` or tmux.
- Service machines are not coding workers. Coding or training does not authorize host reconfiguration, stack deployment or container recreation.
- Never read tokens, `.env` files or Terraform state to discover machine roles.
- Every rental is billable. Ask Praveen first.

| Task | Read |
| --- | --- |
| Addresses, users and roles | [machines](references/machines.md) |
| Remote agents, builds, tests or CI slots | [running](references/running.md) |
| GPU, Docker, shared files or images | [compute](references/compute.md) and [forge limits](references/forge-limits.md) |
| Interactive sessions or hand-offs | [sessions](references/sessions.md) |
| Data placement, checkouts, caches or cleanup | [storage](references/storage.md) |
| Host, service or network administration | [administration](references/administration.md) |
| More compute than the Fleet has | [rentals](references/rentals.md) |
