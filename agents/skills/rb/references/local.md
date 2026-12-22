# Local and forge builds

Use Buildx and forward the required BuildKit flags directly:

```bash
docker buildx build -t example/app:dev --load .
docker buildx build -t example/app:latest --push .
```

Do not send a single build to AWS only because the current shell is on the Mac.
Move the work to `forge` first. Keep public image publishing on Docker Hub.

On `forge`, keep BuildKit garbage collection enabled with a 50 GB cache limit.
Inspect `docker system df` after an unusually large build batch. For immediate
cleanup, remove only old unused build cache and dangling images:

```bash
docker builder prune --force --filter until=168h --reserved-space 50GB
docker image prune --force --filter until=168h
```

Do not run `docker system prune --volumes` or `docker image prune --all` without
a clear request because unused volumes and tagged images can contain work that
must be retained.
