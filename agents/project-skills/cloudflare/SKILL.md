---
name: cloudflare
description: Build, deploy, host, publish, configure, or troubleshoot Cloudflare projects. Covers Workers, Containers, Sandbox SDK, Pages, KV, D1, R2, Workers AI, Vectorize, Agents SDK, Flagship feature flags, Tunnel, Spectrum, canonical redirects, WAF, DDoS, Terraform, and Pulumi. Prefer current Cloudflare docs.
---

# Cloudflare

Your knowledge of Cloudflare limits, pricing, types and config may be stale. Check current docs with the `cloudflare-docs` search tool or https://developers.cloudflare.com/ before citing them. When a reference and the docs disagree, trust the docs.

1. Pick the product from the [decision trees](references/decision-trees.md) or [product index](references/product-index.md).
2. Read `references/<product>/README.md` first. Then open only what you need: `api.md` and `patterns.md` to build, `configuration.md` to set up, `gotchas.md` to debug.
3. Keep an existing project's language. For a new Worker or a Rust question, read [Worker runtime choice](references/worker-runtime.md) and [workers-rs](references/workers-rs/README.md).
4. Before any deploy, run `npx wrangler whoami`. If not signed in, read [auth](references/wrangler/auth.md). For CI, timeouts or network failures, read [deploying](references/deployment.md).

For where to find types, schemas, changelogs and source, read [current sources](references/using-references.md).
