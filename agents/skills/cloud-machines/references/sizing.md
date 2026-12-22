# Size a pool or GitHub Actions runner

Before the next rental or Actions job, use [Cloudlease 0.4.0 or later](https://github.com/avencera/cloudlease/blob/master/crates/cloudlease-cli/README.md#check-cpu-use-during-a-job) on the configured host. Check saved measurements and possible sizes for comparable jobs.

```sh
cloudlease report history --since 7d
cloudlease report sizing --since 7d
```

Choose the smallest class that fits each job or shard and its deadline. Use CPU demand and peak RAM together. Check disk and bandwidth separately. If either measurement is missing or the sample missed the busy phase, measure again before downsizing. Compare elapsed time and total job cost on the same input before you change size.

Sampling is optional. Run `cloudlease report usage` on the Linux host during a busy phase of the actual pool job or in the same GitHub Actions step as the build. For sizing advice, save at least two separate checks of 30 seconds or more on the same lease during busy phases. Use `--seconds 30` for each. Shorter checks are useful for history. The example preserves the job exit status even if sampling fails.

```sh
cloudlease report usage --seconds 30 >&2 &
sampler=$!
status=0
./run-batch.sh || status=$?
wait "$sampler" || true
exit "$status"
```

On an authorized Cloudlease Actions runner with existing passwordless sudo, use `sudo -n /usr/local/bin/cloudlease report usage --seconds 30 >&2 &` for the first line only. Verify that the installed sampler is trusted, root-owned and version 0.4.0 or later. Never elevate the build or run checkout code as root. Leave lease permissions unchanged.

The sampler measures the whole host. Check for other jobs and thread limits. It automatically tries to save when it can read the lease. Without a lease file, results stay local. Use `--no-save` to skip lease access or `--save` to make the sampler fail if it cannot confirm the save. Each run keeps its latest 200 checks.
