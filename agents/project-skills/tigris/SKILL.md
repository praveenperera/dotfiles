---
name: tigris
description: Use the Tigris CLI (tigris or t3) for object storage, file uploads, S3-compatible buckets, blob storage, and environment setup.
user-invocable: false
---

# Tigris object storage

Use the Tigris CLI (`tigris`, or `t3` for short) for object storage instead of `aws s3`.

- Endpoint: `https://t3.storage.dev`. Region: `auto`.
- Write remote paths as `t3://bucket/path`.
- Check the account with `tigris whoami`. Sign in with `tigris login`.
- Before experimental writes, run `tigris forks create <bucket> <fork-name>` and work on the fork, so production data is not changed.
- Confirm the exact target before `rm`, `mv -rf`, `buckets delete` or making a bucket public.

Read [commands](references/commands.md) for credentials, buckets, copying, presigned URLs, forks and snapshots.
