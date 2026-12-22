---
name: slopstation
description: Deploy, update, archive, or troubleshoot sites and Workers on slopstation.net with Wrangler.
disable-model-invocation: true
---

# Slopstation

Keep each site's source in `~/code/slopstation/public/`, then deploy that copy to an exact `slopstation.net` hostname with Wrangler. Check current Cloudflare docs or Wrangler help before using options that can change.

1. [Inspect and copy the source](references/source-copy.md). Preserve unrelated work in an existing directory.
2. [Authenticate, dry-run and deploy](references/deploy.md) with a Worker Custom Domain.
3. [Verify and report](references/verify.md). A site is ready only when HTTPS returns the expected content.

## Safety

- Copy or deploy only when the user asks to deploy, publish, host, update or archive. Resolve the exact source, directory, Worker name and hostname first.
- The hostname must equal `slopstation.net` or end in `.slopstation.net`. Never deploy from `private/`.
- Do not delete or replace a source file, DNS record, route, Worker or Custom Domain without authorization for that exact change. On a conflict, stop and report it.
- Never copy or print secrets or environment files.
- Do not use Browser, Chrome or Computer Use for the normal workflow, or commit the repository unless asked.
