# Deploying

## Deployment Prerequisites

- Verify auth before `wrangler deploy`, `wrangler pages deploy`, or `npm run deploy`:

```bash
npx wrangler whoami
```

- If not authenticated, read `wrangler/auth.md`
- For interactive/local deploys, use `wrangler login`
- For CI/CD, use `CLOUDFLARE_API_TOKEN`
- Deployments can take a few minutes, so use appropriate command timeouts
- If deployment network calls fail due to sandboxing, rerun with `sandbox_permissions=require_escalated`

## Troubleshooting

### Escalated Network Access

If deployment fails due to network issues such as timeouts, DNS errors, or connection resets, rerun the deploy with escalated permissions by using `sandbox_permissions=require_escalated`.
