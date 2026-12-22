---
name: rb
description: Route container image builds between local Docker and rb on macOS, and manage rb builders (only when building/pushing images or operating rb).
---

# rb - container image builds

Choose the build location first. Running an existing image is outside this workflow.

- On `forge` or another Linux build machine, use its [local Docker daemon](references/local.md).
- On the Mac, default to a CPU task on `forge` (`homebased task run --machine forge`), including GPU training images. Build before asking for GPU time. See [fleet](../fleet/SKILL.md) for checkouts.
- Use [AWS through `rb build`](references/aws.md) only for parallel builds beyond the local builder, or when the user asks for AWS.

Read [project management](references/project-management.md) for authentication, projects, SSH keys, status or lifecycle, [registry and cache](references/registry-cache.md) for push targets and caches, and [troubleshooting](references/troubleshooting.md) for readiness, queueing or recovery.

## Constraints

- Keep `RB_TOKEN` in the environment. Never print tokens, credential files or SSH private keys, hand-edit secrets, or invent control-plane URLs or tokens
- Publish public images to Docker Hub
- Prefer `rb stop`, which keeps the cache. `rb cache delete` (destroys compute and cache), `--rotate-key`, `docker system prune --volumes` and `docker image prune --all` need a clear request
