# Providers, classes, and effective cost

Live Worker classes, caps, and `/v1/health` checked on 2026-12-11 (commit `da10f8f`, Worker `0.2.0+da10f8fde962`); provider pricing and stock rows checked on 2026-11-24 unless a row says otherwise. **Always check `~/code/cloudlease/apps/machines/wrangler.jsonc` and `curl -s https://cloudlease-machines.avencera.workers.dev/v1/health` (or `GET /v1/classes`) for live classes, caps, and enabled providers before sizing or quoting a run** — this file is a snapshot. A number that nobody has measured on our machines is listed under [Unconfirmed](#unconfirmed); update that list, and the tables, when a measurement comes in.

## Effective cost

List price is not cost. What a run costs depends on how each machine's time is billed:

```text
work per machine   = total work / speed / machines
billed per machine = boot (if billed) + work per machine + idle tail,
                     rounded up to the billing increment, at least the minimum
run cost           = machines x billed per machine x price
                     + extras (IP blocks, volumes) + GB uploaded x egress price
```

- **Total work** is in DO `c-16`-hours, the unit of the speed model in the batch-compute-providers README. Measure it from one timed unit of the real job when you can.
- **Speed** is the work one machine does per hour relative to a `c-16`. Every bare-metal speed below is an estimate from benchmarks.
- **Boot** is from the create call until the machine joins the pool. It is paid where billing starts at create.
- **Idle tail** is the time after a machine's last job until it is gone: `--idle-limit`, plus the delete: about a second (under a second on Latitude.sh [10]), 31 s to gone on AWS [11], and about 2.5 minutes on phoenixNAP before the server leaves the list [9]. Count it before rounding. On an hourly provider, a machine whose work ends within `--idle-limit` of an hour boundary pays one more hour, so keep the idle limit short there too. Releasing the pool the moment the last job ends removes the tail only for the machines that finished last.
- **Machine count on an hourly provider.** A machine with 25 minutes of work pays a full hour. Choose the fewest machines that meet the deadline, about total machine-hours divided by the whole hours each machine may run, and submit all jobs at once so each machine takes the next job without a gap. Spread over many machines, hourly rounding takes most of the saving: in the worked example, 16 phoenixNAP machines cost 1.8 times as much as 3.

## Providers

| | DigitalOcean | phoenixNAP Bare Metal Cloud | Latitude.sh |
| --- | --- | --- | --- |
| In the Worker | Yes, deployed (`do-s1-1g`; Phase 2E pilot) [14] | Yes, deployed (`pnap-s2-large`, `pnap-s2-small`); live-tested in Phase 4c [9][14] | **Not deployed** (`latitude: null` on `/v1/health`). `lat-m4-medium` was removed in `755a9f3` (2026-12-08) while Latitude.sh's control plane is offline (HTTP 530); adapter and tests stay in cloudlease, previously live-tested in Phase 4d [10][14] |
| Billing | Per second, minimum 60 s or $0.01 [1] | Every started hour in full, minimum 1 hour, charged when the hour starts. The hours run from `provisionedOn`, about 12 minutes after the create. Billing stops at deprovision by the docs; the usage record cannot show it [2][9] | Every started hour in full: a server that lived 3 minutes was charged one hour, $1.25. The line started 52 s after the create. Whether the second hour starts 60 minutes after that line's start is unconfirmed; cloudlease counts each started hour from its own `created_at`, the safe side [10] |
| Boot billed | Yes: from create; cloudlease counts spend from `created_at` [1] | Mostly no: the charge starts at `provisionedOn`, 11m40s after the create on `s2.c2.large`, so provisioning is free. Only the last 1.5 minutes or so, from `provisionedOn` to joined, is billed [9] | On the instant path it cannot be told: the server was `on` within 3 s and the billing line started 52 s after the create, both inside the first billed hour. Unconfirmed outside `deploys_instantly` [10] |
| Boot to joined | 2m12s to 2m17s, measured on `s-1vcpu-1gb` in `nyc3` [4] | 13m08s, measured on `s2.c2.large` in SEA: 11m40s of provisioning, the OS up 71 s later after the cloud-init reboot, joined 17 s after that [9]. Docs: 1 to 15 minutes by OS [2] | 6.0 s, measured on `m4.metal.medium` in CHI with `ubuntu_24_04_x64_lts`: an instant deploy hands over a server that is already running [10]. Docs: about 10 minutes outside `deploys_instantly`. Not measured [3] |
| Boot grace | 8 min [5] | 20 min, kept after Phase 4c [9] | 15 min, kept after Phase 4d [10] |
| Account limit | At least 17 droplets: the reference run used 17 [6] | 1 server (`bmc.servers.max_count`); Praveen has asked phoenixNAP to raise it [2][9] | 2 bare-metal servers per team (`limits.bare_metal`); $100 an hour of spend for a new account. The Worker shares the account's only project [3][10] |
| Egress | 7,000 GiB pooled, then $0.01/GiB [6] | 15 TB a month per location included [6][9] | 20 TB per server, then $0.01/GB [3] |
| Extras | None: classes use the droplet's local disk [1] | /31 IP block, $0.007 an hour ($0.0035 per IP), from `provisionedOn`; it was charged $0.01 for the test hour and is released at once on delete. The first server in a location also creates a location-default private network that stays, untagged, with no usage line [2][9] | None: the test hour had no bandwidth or IP line [10] |

Classes and prices:

| Provider | Type | $/h | CPU, RAM, disk | Speed vs `c-16` | Stock on 2026-11-24 |
| --- | --- | --- | --- | --- | --- |
| DigitalOcean | `c-16` | 0.50 [6] | 16 vCPU (8 cores + SMT), 32 GB, 200 GiB SSD | 1.0 (the unit) | Not checked |
| phoenixNAP | `s3.c3.medium` | 0.47 [2] | i9-14900K, 128 GB, 2 x 2 TB NVMe | About 4.0, estimate [6] | None in any location all day [2][9] |
| phoenixNAP | `s2.c2.large` | 0.40, 0.407 with its IP block [2][10] | E-2388G 8 cores (16 threads), 128 GB, 2 x 1 TB NVMe [9] | About 1.6, estimate from single-thread PassMark [9] | 1 in NLD, 0 in SEA (3:55 PM CT), then SEA had one at 4:16 PM CT; moves within hours [7][9] |
| phoenixNAP | `s2.c2.small` | 0.31, 0.317 with its IP block [2][10] | E-2388G 8 cores, 64 GB, one NVMe | Unconfirmed | 2 in SEA [7] |
| Latitude.sh | `m4.metal.medium` | 1.25 (US) [3][10] | EPYC 9124 16 cores, 128 GB, 2 x 480 GB + 2 x 1.9 TB NVMe | About 2.8, estimate [6] | 1 each in DAL, CHI, MIA2, SJC2 [3]; by 5:09 PM CT only MIA2 and SJC2 in the US. Moves within minutes [10] |
| Latitude.sh | `f4.metal.medium` | 1.52 (US) [3] | EPYC 4564P 16 cores, 128 GB, same disks | About 4.4, estimate [6] | None in the US or EU [3] |

Latitude.sh's pricing page shows the monthly price divided by 730; the API's hourly price is about twice that. Use the API price [3].

Stock is a live fact. A stock-out on phoenixNAP or Latitude.sh fails the create and bills nothing, and a class can list several locations to try in order. Fall-through worked live on Latitude.sh (DAL to CHI) [10] and on AWS (zone 1f to 1b) [11]; on phoenixNAP it is not exercised [9]. The pool stops after three failed creates in a row (`create_failed`) [8].

## Classes and caps

**Always check live state before quoting or creating a pool:** read `~/code/cloudlease/apps/machines/wrangler.jsonc` and run `curl -s https://cloudlease-machines.avencera.workers.dev/v1/health` (matching `version` to the git commit and checking each provider boolean; `GET /v1/classes` with a client or operator token also returns the live caps and classes).

A pool may name only a class listed under `apps.homebased.classes` in `wrangler.jsonc` whose provider is enabled on `/v1/health` and not marked `needs_raised_cap`. Snapshot on 2026-12-11 (`cloudlease` master `da10f8f`, live Worker `0.2.0+da10f8fde962`, `/v1/health`: `digitalocean: true`, `phoenixnap: true`, `aws: true`, `gcp: true`, `latitude: null`) [15]:

| Setting | Live value (2026-12-11) | Notes |
| --- | --- | --- |
| `max_machines_per_run` | `2` | |
| `max_run_hours` | `2` | Caps every run even when a class's own `max_hours` is 4 or 12 |
| `run_spend_cap_usd` | `$12.00` | Clients may only lower it |
| `HOURLY_SPEND_CAP_CENTS` | `600` (`$6.00/h`) | Across every machine not yet confirmed gone; fits one machine of every class up to `aws-96c-nvme*` ($5.51/h) |
| `heartbeat_ttl_secs` | `180` | |
| `boot_grace_secs` | `480` (8 min) | Default for DO, AWS, and immediate GCP; queued GCP Flex-start adds `flex_queue_secs` (18 min on `gcp-l4-flex`); 20 min phoenixNAP, 15 min Latitude.sh |

Deployed non-AWS classes:

- **DigitalOcean:** `do-s1-1g` (1 vCPU, 1 GB, `$0.00893/h`, `max_hours` 1). No `do-c16` class exists yet.
- **phoenixNAP:** `pnap-s2-large` (`$0.407/h` with `/31` IP block, SEA → NLD, `max_hours` 1), `pnap-s2-small` (`$0.317/h`, SEA → NLD, `max_hours` 1).
- **Latitude.sh:** none (`lat-m4-medium` dropped in `755a9f3` while Latitude.sh's control plane is offline; `latitude: null` on `/v1/health`).
- **GCP Compute Engine (`MACHINES_CLASSES_GCP`, single-project pinned to `gen-lang-client-0828469940`):** four starter classes covering Spot, On-Demand, and Flex-start across CPU and L4 GPU VMs (all admitted under live caps; see [GCP Compute Engine](#gcp-compute-engine)) [15]:

| Class | Machine type | Provisioning | Zones (fallback order) | Boot disk / local NVMe | Worker `$/h` ceiling | `max_hours` | Boot grace |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `gcp-n2-4c-spot` | `n2-standard-4` (4 vCPU, 16 GiB) | `spot` | `us-central1-a`, `us-central1-b`, `us-east1-b` | 50 GiB `pd-balanced` / none | `$0.12` | 4 | 8 min |
| `gcp-e2-4c-od` | `e2-standard-4` (4 vCPU, 16 GiB) | `on_demand` | `us-central1-a`, `us-central1-b`, `us-east1-b` | 50 GiB `pd-balanced` / none | `$0.18` | 4 | 8 min |
| `gcp-l4-spot` | `g2-standard-4` (4 vCPU, 16 GiB, 1x L4) | `spot` | `us-central1-a`, `us-east1-b`, `us-west1-b` | 100 GiB `pd-balanced` / 1x 375 GiB NVMe | `$0.60` | 4 | 8 min |
| `gcp-l4-flex` | `g2-standard-4` (4 vCPU, 16 GiB, 1x L4) | `flex_start` (600s queue) | `us-central1-a`, `us-east1-b`, `us-west1-b` | 100 GiB `pd-balanced` / none | `$0.80` | 4 | 18 min |

Deployed AWS Spot classes (`us-east-1`, zones `1f`, `1b`, `1d`; 30 requirement-based classes expanded from `crates/cloudlease-machines/catalog` and launched via EC2 CreateFleet `price-capacity-optimized`; `x*` types excluded). Each class's Worker `price_per_hour_usd` adds EBS root + IPv4 (`$0.01–$0.02/h`) to `spot_max_price_usd`; median actual Spot price across matching pools is typically about half of `spot_max_price_usd` [14]:

| Class (and `-x86` twin) | vCPU | RAM (min) | Root / local NVMe | Spot max / Worker `$/h` | `max_hours` | Live cap status |
| --- | --- | --- | --- | --- | --- | --- |
| `aws-2c` (any arch only, burstable) | 2 | 4–8 GiB | 50 GiB gp3 / none | `$0.06` / `$0.18` (incl. credit headroom) | 12 | Admitted (capped at 2h run) |
| `aws-4c`, `aws-4c-x86` | 4 | 8 GiB | 50 GiB gp3 / none | `$0.25` / `$0.27` | 4 | Admitted (2 machines fit `$6/h`) |
| `aws-8c`, `aws-8c-x86` | 8 | 16 GiB | 50 GiB gp3 / none | `$0.50` / `$0.52` | 4 | Admitted (2 machines fit) |
| `aws-16c`, `aws-16c-x86` | 16 | 32 GiB | 50 GiB gp3 / none | `$0.90` / `$0.92` | 4 | Admitted (2 machines fit) |
| `aws-32c`, `aws-32c-x86` | 32 | 64 GiB | 50 GiB gp3 / none | `$1.80` / `$1.82` | 4 | Admitted (2 machines fit) |
| `aws-48c`, `aws-48c-x86` | 48 | 96 GiB | 50 GiB gp3 / none | `$2.70` / `$2.72` | 2 | Admitted (2 machines fit) |
| `aws-64c`, `aws-64c-x86` | 64 | 128 GiB | 50 GiB gp3 / none | `$3.60` / `$3.62` | 2 | Admitted (1 machine at `$6/h`) |
| `aws-96c`, `aws-96c-x86` | 96 | 192 GiB | 50 GiB gp3 / none | `$5.00` / `$5.02` | 2 | Admitted (1 machine at `$6/h`) |
| `aws-192c`, `aws-192c-x86` | 128–192 | 256 GiB | 50 GiB gp3 / none | `$8.00` / `$8.02` | 2 | `needs_raised_cap: true` |
| `aws-8c-nvme`, `aws-8c-nvme-x86` | 8 | 16 GiB | 40 GiB gp3 / ≥400 GB NVMe | `$0.70` / `$0.71` | 4 | Admitted (2 machines fit) |
| `aws-16c-nvme`, `aws-16c-nvme-x86` | 16 | 32 GiB | 40 GiB gp3 / ≥800 GB NVMe | `$1.30` / `$1.31` | 4 | Admitted (2 machines fit) |
| `aws-32c-nvme`, `aws-32c-nvme-x86` | 32 | 64 GiB | 40 GiB gp3 / ≥1,600 GB NVMe | `$2.60` / `$2.61` | 4 | Admitted (2 machines fit) |
| `aws-64c-nvme`, `aws-64c-nvme-x86` | 48–64 | 96 GiB | 40 GiB gp3 / ≥2,400 GB NVMe | `$3.80` / `$3.81` | 2 | Admitted (1 machine at `$6/h`) |
| `aws-96c-nvme`, `aws-96c-nvme-x86` | 96 | 192 GiB | 40 GiB gp3 / ≥3,500 GB NVMe | `$5.50` / `$5.51` | 2 | Admitted (1 machine at `$6/h`) |
| `aws-96c-nvme-100g-x86` (`x86_64` only) | 96 | 192 GiB | 40 GiB gp3 / ≥30,000 GB NVMe, ≥100 Gbps (`i3en.24xlarge`) | `$3.20` / `$3.21` | 2 | Admitted (1 machine at `$6/h`) |
| `aws-192c-nvme`, `aws-192c-nvme-x86` | 128–192 | 256 GiB | 40 GiB gp3 / ≥5,000 GB NVMe | `$8.50` / `$8.51` | 2 | `needs_raised_cap: true` |

The old single-type `aws-c8a-4xl` class was retired on 2026-12-01 when requirement-based classes landed. Config validation enforces `needs_raised_cap`: any class above `HOURLY_SPEND_CAP_CENTS` or `run_spend_cap_usd` must set it (and any class that fits must drop it), or `/v1/health` returns `503`. For a run that needs a missing class, more than 2 machines, >2 hours, >$12/run, >$6/h, or an `aws-192c*` class, the request to Praveen names the Worker commit and deploy needed: the class, `max_machines_per_run` ≥ `--max`, `max_run_hours` and the class's `max_hours` ≥ `--deadline`, `run_spend_cap_usd` ≥ `--spend-cap`, `HOURLY_SPEND_CAP_CENTS` ≥ `--max` × hourly price in cents, and dropping `needs_raised_cap` on classes the new caps admit.

A homebased pool machine checks `--min-free-disk` against the filesystem holding its CI checkout root (`/root/.local/state/homebased/ci/checkouts`, or its nearest existing ancestor). On phoenixNAP `s2.c2.large` the root filesystem is LVM on one NVMe, 916 GB, enough for one scroll, and the second 1 TB drive is unused [9]. Whether a job can use it, and how Latitude.sh lays out its four drives, is unconfirmed. On AWS `aws-{2..192}c*` classes the root is ~48 GB (50 GiB gp3 volume) [11]; on `aws-*-nvme*` classes the root is 40 GiB gp3 and the local NVMe instance store (400 GB to 30 TB) is unmounted at boot (homebased does not send `boot.prepare.scratch` yet) [14]. Mounting NVMe only at `/scratch` leaves `/root/.local/state/homebased/ci/checkouts` on the 40 GiB root, so a large `--min-free-disk` (such as 80 GiB) will block job admission; either keep `--min-free-disk` within the root's free space and write job data to `/scratch`, or have `--setup-script` mount (or bind-mount) the NVMe filesystem onto `/root/.local/state/homebased/ci/checkouts`.

## AWS spot

AWS spot suits runs that fit inside AWS's free egress or upload little: about a third of DigitalOcean's cost per unit of work, with direct internet egress at $0.09/GB after the AWS Organization's always-free **100 GB/month** [6][13]. **S3 + CloudFront staging adds another 1 TB/month always-free (1.1 TB/month total, org-wide):** EC2 → same-region S3 is $0 (the cloudlease VPC has an internet gateway and no NAT gateway), S3 → CloudFront is $0, and CloudFront's **Pay-As-You-Go** always-free tier includes 1 TB/month egress and 10M HTTP/HTTPS requests (do not use CloudFront's $0 flat-rate plan, which caps at 100 GB) [13]. Stage outputs to same-region S3 and pull them over HTTPS via CloudFront (using OAC + signed URLs/cookies for private buckets; split objects over CloudFront's 30 GB limit; S3 temporary storage is ~$0.023/GB-month and requests are $0.005/1,000 PUTs and $0.0004/1,000 GETs). AWS is **not** in Cloudflare's Bandwidth Alliance, so Cloudflare in front of S3 still incurs $0.09/GB on origin pulls [13]. For paid egress (direct uploads to external hosts past 100 GB/month, or total egress past 1.1 TB/month), AWS spot beats included-bandwidth hosts below about 1 GB paid upload per `c-16`-hour of work and loses above about 3 GB [6]. Inbound is free, and S3 reads in us-east-1 (the Vesuvius open-data bucket) are free in-region [6]. Prices: `c7a.4xlarge` $0.329/h, `c8a.4xlarge` $0.366/h, plus about $0.021/h of EBS and IPv4, per second with a 60 s minimum [6]. In the Phase 4f test, `c8a.4xlarge` cost $0.3721/h in zone 1b, unchanged from 2:00 PM CT through the test; 1f, the cheapest at $0.29, had no capacity for either create [11].

Measured in Phase 4f (two `c8a.4xlarge` machines in us-east-1b) and subsequent wide-spot deploys [11][14]:

- **In the Worker.** 30 requirement-based classes (`aws-{2..192}c*`, `aws-*-nvme*`, `-x86` twins, and `aws-96c-nvme-100g-x86`), launched via EC2 CreateFleet (`instant`, `price-capacity-optimized`) across `us-east-1` zones `1f`, `1b`, `1d`, under the live caps in [Classes and caps](#classes-and-caps) (`$12/run`, `$6/h`, `2 machines`, `2 hr`).
- **Boot to joined.** 18.5 s and 19.0 s from the create (19 s on `aws-4c` / `c5a.xlarge` in the 2026-12-01 wide-spot smoke [14]). Boot grace is 8 minutes.
- **Release to gone.** 31 s; billing stops at `shutting-down`.
- **Billing.** About $0.035 for both Phase 4f instances, computed from instance times (197 s and 129 s) at the Spot price. AWS's own billing lines had not appeared yet. The Worker counted $0.058 from create to `gone_at` at the class price, the safe side.
- **Interruption.** An instance terminated outside the Worker ended its lease `interrupted` 75 s later, at the Worker's next whole-minute check after EC2 reported `terminated`. Its job ended `JOB_FAILED` with `machine_released` (`reason: interrupted`, `output_lost: true`); homebased (v0.37.0) neither retried it nor created another machine. Current homebased (`--job-retries`, default 2) reruns such a job, and the Worker launches through EC2 CreateFleet (`price-capacity-optimized`) across all pools configured for the class (it does not exclude previously interrupted pools, so a replacement can land in the same pool). A live AWS FIS interruption on 2026-11-25 reran the job on a second machine and it succeeded.
- **Spot quota.** "All Standard Spot Instance Requests" (`L-34B43A08`, last checked 2026-11-30) is 256 vCPUs in `us-east-1`: enough for two 96-vCPU machines or 16 machines of 16 vCPUs with no headroom. For larger fleets, request 320+ vCPUs so a replacement can launch while an old instance is still `shutting-down`.

Runs of 1–2 machines up to 2 hours and $12 (and up to $6/h across machines, including NVMe classes up to `aws-96c-nvme*` and `aws-96c-nvme-100g-x86`) work under the live Worker caps today. Larger runs (more machines, longer deadlines, higher spend, or `aws-192c*`) need a Worker cap raise commit + deploy (and a higher Spot quota if total vCPUs exceed 256) with Praveen's approval [11][14].

Add spot interruption to the cost of any AWS estimate [6]:

- **Rates.** The Spot Advisor's monthly frequency of interruption in us-east-1 is 5 to 10% for `c7a` and 10 to 15% for `c8a`. The chance during one run of about an hour is far lower, a few percent per machine; the README estimates it and has not measured it.
- **Cost of a loss.** AWS charges nothing for a spot machine it interrupts in its first hour. After that, a loss costs the hours that machine had run, about $0.40 to $1.20, plus the delay of rerunning its job.
- **Mitigation.** The requirement-based classes launch through an EC2 `instant` CreateFleet (`price-capacity-optimized`) across all matching types and zones in the catalog (every launch offers the full pool set; no per-run pool exclusion is applied after an interruption).

## GCP Compute Engine

GCP Compute Engine VMs run in Praveen's single personal project `gen-lang-client-0828469940` (`ppraveen25@gmail.com`, billing `billingAccounts/01F7A9-33C44E-F1CDD1`), provisioned by `infra/gcp-machines` on `forge` (never apply `infra/gcp-machines` from `main`, where `gcloud` is authed to Sequence/InfraOps) [15].

- **Single-account/project pinning.** Both `infra/gcp-machines` (`./tf.sh`, `./mint-key.sh`, and Terraform preconditions) and the Worker (`GCP_SERVICE_ACCOUNT_KEY` + `GCP_PROJECT` + `GCP_SERVICE_ACCOUNT_EMAIL` + `MACHINES_CONFIG.gcp_launch`) refuse any mismatched account, project, or billing account and fail closed across health, creates, alarms, deletes, and sweeps.
- **Provisioning models.**
  - **`spot`**: preemptible Spot VMs (`SPOT`, `instanceTerminationAction=DELETE`, multi-zone stockout fallback).
  - **`on_demand`**: non-preemptible `STANDARD` VMs (multi-zone stockout fallback).
  - **`flex_start`**: Dynamic Workload Scheduler (`FLEX_START`, `NO_RESERVATION`, `maxRunDuration` 10m–7d). Supports immediate multi-zone fallback (`flex_queue_secs: 0`) or queued DWS allocation (`flex_queue_secs: 90..=7200`, adding `flex_queue_secs` to boot grace).
- **Billing & safety.** Compute Engine bills per second with a 60 s minimum. Every VM carries `maxRunDuration` + `instanceTerminationAction=DELETE` as a server-side deadline backstop, auto-deleted boot disk and local NVMe SSDs, `enable-oslogin=FALSE` + `block-project-ssh-keys=TRUE`, and the zero-privilege `cloudlease-machines-vm` service account with zero OAuth scopes. GPU classes (`gcp-l4-spot`, `gcp-l4-flex`) boot `ubuntu-accelerator-2404-amd64-with-nvidia-580` with pre-installed NVIDIA drivers.
- **Presence & sweeps.** Presence checks read instance status (`TERMINATED`/`STOPPING` ends the lease `interrupted` and deletes immediately); the 5-minute `aggregatedList` sweep fails closed if any zone is unreachable or reports `PARTIAL_SUCCESS`.

## Worked example: the afv-clean reference run

The run cleans 16 scrolls, one job each: 27.0 `c-16`-hours of work in all, about 120 GB uploaded to Hugging Face, and up to about 80 GB of disk per job [6]. The goal is to finish in about 3 hours, as the reference run on 16 DigitalOcean droplets did.

| Option | Machines | Billed per machine | (a) Little upload, compute only | (b) This run, 120 GB uploaded | Wall time | Can run today |
| --- | --- | --- | --- | --- | --- | --- |
| `forge` (reference timing from retired `code`) | 1 | $0 | $0 | $0 | About 22 h, or 11 h without GPU jobs [6] | Yes |
| DigitalOcean `c-16`, `--idle-limit 3m` | 16 | 2.5 min boot + 1.69 h work + 3 min idle = 1.78 h; 28.5 h x $0.50 | **$14.24** | **$14.24** | About 3 h | Needs a `do-c16` class and higher caps; `c-16` stock unchecked |
| Same, default `--idle-limit` (10m) | 16 | 1.90 h; 30.3 h x $0.50 | $15.17 | $15.17 | About 3 h | As above |
| phoenixNAP `s3.c3.medium`, one job each | 16 | 0.42 h work + boot, rounded to 1 h; 16 h x $0.47 | $7.52 | $7.52 | About 1 h | No: quota 1, no stock |
| phoenixNAP `s3.c3.medium`, `--max 3 --slots 2`, `--idle-limit 3m` | 3 | 2.25 h work + up to 0.35 h boot + 3 min idle, rounded to 3 h; 9 h x $0.47 | **$4.23**; worst case one more hour each, $5.64 | **$4.23**; worst case $5.64 | About 2.6 h | No: quota 1, no stock |
| Latitude.sh `m4.metal.medium` | 2 (team limit) | 4.82 h work, rounded to 5 h; 10 h x $1.25 | $12.50 | $12.50 | About 5 h | No: `lat-m4-medium` dropped (`latitude: null`) while Latitude.sh control plane is offline [14] |
| AWS spot `c8a.4xlarge`, us-east-1 | 16, one job each | 0.58 h work (1.69 h ÷ speed 2.9) + 19 s boot + 3 min idle + 31 s to gone, per second; 9.3 h of work x $0.393 (the measured $0.3721 Spot price plus a 150 GiB volume and IPv4) = $3.65, plus about $0.39 for boot, idle and release [11] | $4.05 [11] | $14.85 direct ($5.85 with unused 100 GB free tier); **~$4.05** if staged to us-east-1 S3 and pulled via CloudFront (within 1 TB/mo free tier) [11][13] | About 0.6 h | Needs higher caps (live cap is 2 machines / $6/h) and a 150 GiB root class (or NVMe-backed scratch/checkouts with `--min-free-disk` sized to the checkout filesystem); Spot quota fits 16 with no headroom [11][14] |
| AWS spot `c7a.4xlarge`, us-east-1 | 16, one job each | 0.77 h work (1.69 h ÷ speed 2.2), per second; 12.3 h x $0.350 | $4.30 | $15.10 direct ($6.10 with unused 100 GB free tier); **~$4.30** via S3 + CloudFront [13] | About 0.8 h plus boot | As above |

The `c8a` row is Phase 4f's estimate [11]: the README's 9.3 machine-hours at speed 2.9, priced at the Spot price measured in zone 1b, plus the measured boot, a 3-minute idle tail and the release, about $4.05; about $3.45 if every machine landed in 1f at $0.29. The `c7a` row uses the batch-compute-providers README's "Cost of the run" table [6]: machine-hours at speed 2.2, priced as spot plus EBS and IPv4, without boot or the idle tail. Both leave out interruption (below). The flat-bandwidth rows cost the same in both scenarios, because each provider includes far more than 120 GB: 7,000 GiB pooled on DigitalOcean, 15 TB per location on phoenixNAP, 20 TB per server on Latitude.sh. The phoenixNAP IP block adds a few cents. Inbound is free everywhere, so the 540 GB downloaded from Hugging Face costs nothing.

Interruption rates and the cost of a loss are under [AWS spot](#aws-spot). Each AWS machine here works 0.6 to 0.8 h, so most of its life falls in the first hour, which AWS does not charge when it interrupts (derived from the speeds above and a boot of about 19 s [11]).

What this run should pick:

- If it can wait a day, use `forge` (reference timing above was on retired `code`).
- If it must finish in about 3 hours today and outputs must upload straight from the workers to Hugging Face without staging, use DigitalOcean `c-16` with 16 machines, about $14.24. Ask for `--spend-cap 18` and the Worker changes above. Direct AWS upload costs more here ($14.85 [11]). DigitalOcean's own stock was not checked.
- If outputs can stage to `us-east-1` S3 (chunking any file >30 GB) and be pulled to `forge` over CloudFront Pay-As-You-Go (then pushed to Hugging Face from `forge`), the modeled 16 × `c8a.4xlarge` AWS spot run drops to **about $4.05** (+ pennies of S3 storage/requests) once the Worker's caps and disk layout allow it, matching phoenixNAP without waiting on bare-metal stock [13][14]. (Using 1–2 larger `aws-*-nvme*` machines under today's caps would draw from different CPU families and needs its own timed benchmark before estimating cost or 2-hour completion.)
- Once phoenixNAP raises the quota to 3 or more and `s3.c3.medium` is in stock, use 3 of them with 2 slots each, about $4.23, with no S3/CloudFront staging needed. Do not use 16: every machine pays a full hour for 25 minutes of work.
- For paid egress (direct external uploads past 100 GB/month, or total pulls past the 1.1 TB/month combined free tier), the 1 GB / 3 GB per `c-16`-hour rule applies; this run uploads about 4.4 GB per `c-16`-hour (120 GB over 27 hours), which puts direct uploads on the flat-bandwidth side.

The per-machine work is an average. Scrolls range from 15 to 47 GB, so the largest job sets the wall time and its `--kill-after`.

## Unconfirmed

Update this list, and the tables above, when a measurement lands.

| Number | Where it will come from |
| --- | --- |
| phoenixNAP: whether a deprovision just before an hour boundary avoids the next hour. Phase 4c saw the hour charged up front at `provisionedOn`, so when billing stops is not visible; the docs say at deprovision | A server that crosses an hour |
| phoenixNAP: boot to joined for `s3.c3.medium` (13m08s on `s2.c2.large` [9]) | The first `s3.c3.medium` create |
| phoenixNAP: speed of `s2.c2.large` and `s3.c3.medium` on our work (both are estimates) | A timed scroll on each |
| phoenixNAP: whether jobs can use the second NVMe, unused on `s2.c2.large` [9]; free disk after boot on `s3.c3.medium` | The first pool that needs it |
| Latitude.sh: whether the second hour starts 60 minutes after the billing line's start | A server that crosses an hour |
| Latitude.sh: boot to joined, and whether boot is billed, outside `deploys_instantly` (6.0 s on the instant path [10]) | A create on a plan, site or OS that does not deploy instantly |
| Latitude.sh: free disk after boot, and whether jobs can use the extra NVMe drives | The first pool on it |
| Latitude.sh: speed of `m4` and `f4` on our work | A timed scroll |
| DigitalOcean: boot to joined for `c-16` (measured only on `s-1vcpu-1gb`) | The first `c-16` pool |
| All: download speed from Hugging Face | The first timed scroll on each provider |
| AWS: its own billing lines for Phase 4f; the $0.035 is computed from instance times [11] | Cost Explorer, usually within a day |
| AWS: boot on `c7a.4xlarge`, the fall-through type (about 19 s on `c8a.4xlarge` [11]) | The first `c7a` machine |
| AWS: chance that a machine is interrupted during a run of about an hour (the README estimates a few percent) | The first spot runs |
| GCP: live boot-to-joined, release-to-gone, Flex-start queue wait, and actual billing lines across `gcp-n2-4c-spot`, `gcp-e2-4c-od`, `gcp-l4-spot`, `gcp-l4-flex` | The first live GCP runs on `gen-lang-client-0828469940` |

## Sources

1. `~/code/research/dev-infra/cloudlease/README.md`, Phase 2C result, "Spend caps" (DigitalOcean billing docs, pages updated 2026-11-17)
2. `~/code/research/dev-infra/batch-compute-providers/README.md`, "phoenixNAP" (billing KB, specs, live reads)
3. Same README, "Latitude.sh", and the Phase 4d progress notes; boot grace from the 4d design
4. `~/code/private-workbench/ops/cloudlease/machines-deploy.md`, "Pool notes learned in the pilot" (Phase 2E)
5. homebased `docs/temporary-machines.md`
6. `~/code/research/dev-infra/batch-compute-providers/README.md`, "Recommendation" (break-even rule), "Comparison", "Reference run" (including "Cost of the run"), "Our own machines", and "Risks" (spot interruption)
7. Phase 4c progress notes (`phase4c-progress.md` in the cloudlease run directory): stock check at 3:55 PM CT on 2026-11-24, and the test deploy with phoenixNAP enabled
8. cloudlease README, Phase 4b result, "Locations"; homebased `docs/temporary-machines.md`, "Lifecycle"
9. `~/code/research/dev-infra/cloudlease/README.md`, "Phase 4c result (2026-11-24)": the first live phoenixNAP test, one `s2.c2.large` in SEA
10. Same README, "Phase 4d result (2026-11-24)": the first live Latitude.sh test, one `m4.metal.medium` in CHI
11. Same README, "Phase 4f result (2026-11-24)": the first live AWS Spot test, two `c8a.4xlarge` in us-east-1b; the AWS boot grace from "Phase 4e result"
12. `apps/machines/wrangler.jsonc` on cloudlease master 7ad650c, unchanged since 9f3ac11, the commit Phase 4f deployed
13. AWS Data Transfer & CloudFront Pay-As-You-Go always-free tier (100 GB/mo direct AWS DTO + 1 TB/mo CloudFront DTO, $0 S3 → CloudFront origin fetch, $0 same-region EC2 → S3 without NAT gateway, 30 GB CloudFront object cap, AWS absent from Cloudflare Bandwidth Alliance), checked 2026-11-30; also recorded in `~/code/research/dev-infra/batch-compute-providers/README.md`
14. `~/code/cloudlease/apps/machines/wrangler.jsonc` on master `755a9f3` ("Silence idle sweep alerts and drop Latitude class (#20)", 2026-12-08), live Worker `https://cloudlease-machines.avencera.workers.dev/v1/health` (`0.2.0+755a9f311049`, checked 2026-12-10), and `~/code/private-workbench/ops/cloudlease/machines-deploy.md` (deploys through 2026-12-04)
15. `~/code/cloudlease/apps/machines/wrangler.jsonc` on master `da10f8f` (PRs #23, #24, #25, #27, 2026-12-11), live `infra/gcp-machines` apply on `gen-lang-client-0828469940` (`ppraveen25@gmail.com`), and live `/v1/health` (`0.2.0+da10f8fde962`, `gcp: true`, HTTP 200, checked 2026-12-11)
