# Extra compute beyond the Fleet

Before the next rental or GitHub Actions job, run `cloudlease report history --since 7d` and `cloudlease report sizing --since 7d` on the configured host with Cloudlease 0.4.0 or later. Choose the smallest size that fits CPU demand, peak RAM, disk and the deadline. If measurements are missing, you can run `cloudlease report usage --seconds 30` during a busy phase of the same Linux job. See [how to size a pool or runner](../../cloud-machines/references/sizing.md).

When a task needs more compute than these machines can give in time, rent it through these tools rather than ad hoc scripts. Every rental is billable: ask Praveen before creating one.

- CPU batch work (many independent jobs): homebased pools of temporary machines leased through cloudlease, on phoenixNAP, AWS Spot, or GCP Compute Engine (Spot, On-Demand, and Flex-start, pinned to personal project `gen-lang-client-0828469940`). Each machine joins the Fleet and runs ordinary homebased jobs, and cloudlease enforces a hard deadline, an orphan sweep, and spend caps. AWS Spot is usually cheapest for compute, with up to **1.1 TB/month** of free egress across the AWS Organization (100 GB direct + 1 TB pulled from same-region S3 through CloudFront Pay-As-You-Go; AWS is not in Cloudflare's Bandwidth Alliance). Read the `cloud-machines` skill to pick the provider and class.
- Container image builds: `rb` (rembuild), which leases its builders through cloudlease; see the `rb` skill.
- GPU work: the homebased GPU queue on `forge` first. Rented GPUs need Praveen's explicit go-ahead.
  - On trusted GCP hosts (pinned to personal project `gen-lang-client-0828469940`), cloudlease offers L4 GPU Spot and Flex-start classes (`gcp-l4-spot`, `gcp-l4-flex`); see the `cloud-machines` skill.
  - On untrusted rented hosts such as Vast.ai, use CloudDeck (`~/code/cloudeck` on the Mac mini), a Cloudflare Worker work queue whose workers get only a one-time, queue-scoped token. Never put such a host in the Fleet. CloudDeck has been idle since August 2026: its deploy is older than master and production lacks the managed-pool secrets, so plan a refresh before relying on it.
  - Serverless GPU containers on Modal or Beam go through ExecDeck (`~/code/execdeck` on the Mac mini).
