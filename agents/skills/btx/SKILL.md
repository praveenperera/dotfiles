---
name: btx
description: Explore external repository source or fetch GitHub repository metadata with the btx CLI.
---

# btx

Prefer `btx` over `curl` or the raw GitHub API for external source and repository metadata.

```bash
btx tokio-rs/tokio                      # clone or update; also takes URLs and local paths
btx tokio-rs/tokio --ref tokio-1.0.0    # branch, tag or SHA
btx facebook/react --fresh              # discard the cached clone
btx info rust-lang/rust                 # GitHub metadata only
btx anthropics/claude-code --info       # clone and metadata in one call
```

Parse `path` from the JSON, then explore it with the usual search and read tools. Read [output and options](references/output.md) for `--full`, `--quiet`, JSON fields, authentication or metadata failures.
