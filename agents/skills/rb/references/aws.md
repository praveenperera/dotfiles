# Parallel AWS build

Forward the intended Buildx flags after `--`; do not run bare Buildx against an
rb tunnel. Prefer installed `rb <command> --help` if flags differ from this skill.

```bash
rb build -- -t example/app:dev --load .
rb build -- -t example/app:latest --push .
```

Pass `--project` only when the user names one. Otherwise use rb's project
resolution. A build creates a missing project with default policy; use
`rb project init` only for requested custom policy. Do not assume ARM or
multi-architecture defaults; pass the required platform in the Buildx arguments.
The first build after idle can take longer while remote compute starts.
