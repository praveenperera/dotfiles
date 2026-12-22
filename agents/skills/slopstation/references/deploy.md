# Deploy with Wrangler

Keep the project configuration as the source of truth.

## Tool ownership

Use Wrangler for Worker builds, deployments, versions, and Custom Domains.

Use `cmd cf` only for operations shown by `cmd cf --help`. The known command surface supports account billing reports and canonical redirect rules. Its DNS mutation is limited to the `www` record used by the redirect workflow. It is not a general DNS or arbitrary-subdomain command.

For a Worker Custom Domain, do not create an A or CNAME record first. Wrangler registers the Custom Domain, and Cloudflare creates the required DNS record and certificate.

If a hostname has an incompatible DNS record or another Worker mapping, stop and report the exact conflict. Do not use `cmd cf` to replace it.

## Check authentication

Run:

```bash
npx wrangler whoami
```

Use the existing Wrangler OAuth session when it is available. In non-interactive environments, use a securely configured `CLOUDFLARE_API_TOKEN`. Do not ask the user to paste a token into chat.

If authentication is missing, report the required `wrangler login` or token setup. Do not switch to browser control.

## Build and check the deployment

Run the project's normal install and build commands from its Slopstation copy. Then run an exact dry run with the same configuration, Worker name, and hostname intended for production.

For a project-level Wrangler configuration:

```bash
npx wrangler deploy \
  --name <worker-name> \
  --domain <hostname> \
  --dry-run
```

For generated vinext output:

```bash
npx wrangler deploy \
  --config dist/server/wrangler.json \
  --name <worker-name> \
  --domain <hostname> \
  --dry-run
```

Fix build or configuration errors before deployment. A dry run checks the build output, but it does not prove that the live hostname is free of conflicts.

## Deploy the Custom Domain

Remove only `--dry-run` from the verified command. For vinext:

```bash
npx wrangler deploy \
  --config dist/server/wrangler.json \
  --name <worker-name> \
  --domain <hostname>
```

Do not add a separate DNS record. The `--domain` option attaches the exact hostname as a Worker Custom Domain and lets Cloudflare manage DNS and TLS.

Use a Worker route instead only when the site has a separate origin server. A static site or vinext Worker is the origin, so use a Custom Domain.
