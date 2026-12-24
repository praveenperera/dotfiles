# Machines

| Machine | Address / SSH user | Role |
| --- | --- | --- |
| Mac mini (`main`, via Tailscale) | Local macOS, `praveen` | Main workstation, local agents, and macOS/iOS work |
| `forge` (`forge.local`) | `192.168.1.30`, `praveen` | Bare-metal Ubuntu 26.04 RTX 5090 host (`hostctl`-managed); coding agents, compilation, Docker, training, and GPU workloads (`https://forge.camel-scylla.ts.net/`) |
| `server.local` | `192.168.1.50`, `root` | Separate Proxmox host for the service containers below |
| `media.local` | `192.168.1.11`, `root` | Plex, Jellyfin, downloads, media automation, and home dashboard |
| `bitcoin.local` | `192.168.1.10`, `root` | Bitcoin Knots, electrs, and mempool |
| `unifi.local` | `192.168.1.12`, `root` | UniFi Network and its database |
| `misc.local` | `192.168.1.14`, `root` | General services; currently a Docker registry |
| `lookout.local` | `192.168.1.15`, `root` | Dashboards and watchers: freezerwatch (freezer temperature alerts) |

These are configured roles and addresses, not proof that a machine is online. Confirm the current machine; do not assume the shell is on the Mac mini. (`storm` in `~/code/homelab/hostctl/hosts/storm.toml` is only preparation: the machine has not been received, is not expected before January 2027 and has never been set up.)
