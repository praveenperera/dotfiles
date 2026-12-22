# Inspect and copy the source

## Inspect the project

Inspect these files when present:

- `package.json` and its build or deploy scripts
- lockfiles and the selected package manager
- `wrangler.json`, `wrangler.jsonc`, or `wrangler.toml`
- `.openai/hosting.json`
- framework configuration and generated build output

Determine whether the project is:

- a plain static site
- a Vite or React application
- a Worker with Static Assets
- a vinext or ChatGPT Sites application

Do not assume that a valid site build contains a root `index.html`. A vinext build normally uses:

- `dist/server/wrangler.json`
- `dist/server/index.js`
- `dist/client/`

## Keep the Slopstation source copy

Store each site in a directory under `~/code/slopstation/public/` named from its subdomain. For example:

```text
coldcard.slopstation.net -> ~/code/slopstation/public/coldcard/
```

`~/code/slopstation/private/` holds sites served only on the tailnet. Never deploy a site from `private/` to Cloudflare. The repository is `praveenperera/slopstation` on GitHub, and it is private.

For a multi-label subdomain, preserve all labels before `slopstation.net` and join them with hyphens. Use `root` for the apex site.

Copy the deployable source project, not only its generated output. Exclude:

- nested `.git` directories
- `node_modules` and package-manager caches
- generated build and test caches that the build can reproduce
- `.env` files, credentials, private keys, and secrets
- operating-system metadata

If the destination does not exist, create it and copy the source. If it exists, inspect its Git status and compare it with the source before updating it. Preserve unrelated or newer destination changes. Do not use a destructive sync option such as `--delete`.

Build and deploy from the Slopstation copy so that the archived source matches the deployed site. Do not commit or push the Slopstation repository unless the user asks.
