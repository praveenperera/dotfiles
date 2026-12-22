# Resolve workflow

## Core workflow

1. Choose the media type and describe the intended role, mood, subject, or look.
2. List reusable candidates before fetching when an existing asset may fit.
3. Resolve fresh only when no candidate is a trustworthy match.
4. Use the returned path or block; read `.media/index.md` for the inventory.
5. Register outputs from external transforms with `resolve --from`.

```bash
node <SKILL_DIR>/scripts/resolve.mjs --type <type> --intent "<description>" --candidates --project .
node <SKILL_DIR>/scripts/resolve.mjs --type <type> --intent "<description>" --project .
node <SKILL_DIR>/scripts/resolve.mjs --type <type> --from <file-or-url> --project .
```

The command returns one resolved path or paste-ready block and records it in `.media/manifest.jsonl`. For resolver types, flags, reuse rules, manifests, adoption, stats, and examples, read [resolver.md](resolver.md).
