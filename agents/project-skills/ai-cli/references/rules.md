# CLI design rules

## The 15 Rules

### 1. Noun-verb subcommand structure
`myctl resource action` - turns discovery into deterministic tree search via `--help`. Follow `gh pr list`, `kubectl get pods`, `aws s3 ls`. Avoid flat verb-only (`create-user`, `list-users`) or mixed patterns.

### 2. `--json` flag on every data-producing command
JSON to stdout, all noise (progress, warnings, logs) to stderr. Keep JSON flat, consistent types. JSONL for streaming. `--json field1,field2` with `--jq` for inline filtering (like `gh`).

### 3. Semantic exit codes
Not just 0/1. Use: 0=success, 1=general failure, 2=usage error, 3=not found, 4=permission denied, 5=conflict. Document them, keep stable across versions and subcommands.

### 4. `--quiet` flag
Bare values, one per line. Perfect for piping: `myctl user list -q | xargs -I{} myctl user delete {}`.

### 5. `--dry-run` flag
Preview changes as structured diff without applying.

### 6. `--yes` / `--no-prompt` flag
Skip all interactive prompts. Agents can't type "y".

### 7. Auto-TTY detection
Human format for terminal, machine format for pipes. `gh` auto-switches to tab-delimited with no color/truncation when piped.

### 8. Structured errors
Include: error code (machine-parseable string), failing input (echo back what was sent), `retryable: true/false`, and suggestions. In `--json` mode, errors are also JSON. Never swallow errors silently. Never mix errors into stdout.

### 9. Consistent flag naming
Same flag does same thing in every subcommand. `--output` is always `--output`, not `--format` in one place and `--output` in another.

### 10. Idempotent operations
Prefer `ensure`/`apply`/`sync` over `create`/`delete`. When not possible, use `--if-not-exists` or distinct exit code (5) for "already exists".

### 11. Self-documenting help
Mark required vs optional. List valid enum values inline (`--env: dev, staging, prod` not just `--env string`). Show defaults. Show realistic examples. Most-used flags first.

### 12. `--stdin` / `-f -` support
Read input from pipe. Document explicitly.

### 13. Flat, stable JSON schema
Field names and types are a contract. Breaking changes cause silent agent failures. Version output schema with `api_version` field.

### 14. Introspection commands
`config show`, `auth status`, `version --json`. Optional: `commands` (flat list), `schema` (JSON Schema export).

### 15. Respect `NO_COLOR`
Strip formatting when not a TTY. Support `NO_COLOR=1` env var.

## Anti-Patterns That Break LLM Usage

- Exit 0 on error
- Prompting for confirmation when stdin is a pipe
- Printing headers/decoration to stdout
- Color escape codes in piped output
- Paginating output (like `less`) in pipe context
- Inconsistent field naming across commands
- Requiring temp files instead of supporting stdin
