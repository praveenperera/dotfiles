# Output and options

`<repo>` is `owner/repo`, an HTTPS or SSH URL, or a local path (validates and returns info). `btx info` only supports GitHub (`owner/repo` or a `github.com` URL).

**Options (clone):**
- `--fresh` / `-f`: Force fresh clone (removes cached version)
- `--ref <ref>` / `-r <ref>`: Checkout specific branch, tag, or SHA
- `--full`: Clone complete history (default: single-branch)
- `--quiet` / `-q`: Suppress progress logs
- `--info` / `-i`: Also fetch GitHub repository metadata into a `github` object

## Clone

JSON with repo location. With `--info` on a GitHub source, includes `github`:

```json
{
  "path": "/Users/you/.cache/cmd/repos/github.com/owner/repo",
  "url": "https://github.com/owner/repo",
  "branch": "main",
  "updated_at": "2025-01-16T...",
  "stale": false,
  "github": {
    "full_name": "owner/repo",
    "owner": "owner",
    "owner_type": "Organization",
    "private": false,
    "archived": false,
    "fork": false,
    "default_branch": "main",
    "pushed_at": "2025-01-15T...",
    "description": "..."
  }
}
```

Without `--info`, the `github` field is omitted. If `--info` fails (network/auth), clone still succeeds and `github` is omitted (warning logged).

## `btx info`

Metadata only (hard-fails if not GitHub or the API call fails):

```json
{
  "url": "https://github.com/owner/repo",
  "github": {
    "full_name": "owner/repo",
    "owner": "owner",
    "owner_type": "Organization",
    "private": false,
    "archived": false,
    "fork": false,
    "default_branch": "main",
    "pushed_at": "2025-01-15T...",
    "description": "..."
  }
}
```

Auth for metadata uses `GITHUB_TOKEN`, `GH_TOKEN`, or `gh auth token` when available.
