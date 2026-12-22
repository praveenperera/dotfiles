# Verify and report

## Verify without a browser

Check public DNS through independent resolvers:

```bash
dig @1.1.1.1 <hostname>
dig @8.8.8.8 <hostname>
```

Check HTTPS, redirects, response content, and one built asset when applicable:

```bash
curl --fail --silent --show-error --location \
  --dump-header /dev/stderr \
  https://<hostname>/
```

Verify expected page text in the response. Do not report success from DNS or HTTP status alone.

## Report the result

Report:

- source project and Slopstation copy path
- copied or preserved files and all exclusions
- build command
- Worker name and deployed version when Wrangler provides it
- exact Custom Domain URL
- DNS results
- HTTPS status and expected-content result
- any unresolved conflict or propagation delay
- the exact redeploy command

Do not report a hostname as ready until HTTPS returns the expected site content.
