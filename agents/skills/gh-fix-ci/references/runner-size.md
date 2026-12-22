# Check runner size

Find the slow step in each shard before increasing the runner size. Before the next Actions job, use Cloudlease 0.4.0 or later to run `cloudlease report history --since 7d` and `cloudlease report sizing --since 7d` on the configured host. Check CPU use, peak RAM and disk needs. Compare total job costs on the same input for sizes that meet the deadline.

For missing measurements, you can run `cloudlease report usage --seconds 30` alongside the busy phase in the same authorized Linux step. It tries to save automatically with a readable lease. Use `--no-save` for local results only. Follow the [runner example](../../cloud-machines/references/sizing.md) to preserve the job exit status. Only the trusted, installed sampler may use existing passwordless sudo on an authorized Cloudlease runner. Never elevate the build or change lease permissions.
