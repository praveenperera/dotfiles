# Administer machines and services

- For compute administration, read `~/code/homelab/hostctl/` and `~/code/homelab/hostctl/hosts/forge.toml` (plus `fleet.toml`). Do not rerun provisioning or `hostctl apply` for routine work. System telemetry lives at `https://forge.camel-scylla.ts.net/monitor/` and `/netdata/` on `forge`.
- For service administration, read the `praveenperera/homelab` repo (`~/code/homelab`): `README.md`, `main.tf`, `server/etc/avahi/hosts`, `stacks/<name>/`, or `justfile`. Service stacks use `/opt/stack` in their containers; `server.local` and its Proxmox service containers are managed there rather than as Homebased Fleet peers.
- For the home network itself (router, Wi-Fi access point and controller, IoT devices, and LAN diagnostics), read `~/code/private-workbench/ops/homelab/home-network.md`. It is private, so keep its details out of public repos.

Locate the homelab checkout if it is elsewhere. Check current configuration and live state when a task depends on an address, driver, installed tool, or available resource.
