---
name: aps
description: Search academic papers, citation graphs, authors, and local paper collections with the aps CLI. Use for literature scans, $aps, or /aps. Excludes general web search.
---

# aps - academic paper search

Start with `aps --help`, then the subcommand's `--help` before relying on a flag, because installed binaries can lag this skill. Do not infer flags from examples.

- Discover with unified search first: `aps search "retrieval augmented generation evaluation" --since 2024`
- Look up with `aps paper`, `citations`, `references` or `author`
- Use `aps s2` or `aps oa` only for a provider-specific need. ChinaRxiv works only through unified commands
- Add `-F json` when parsing, joining or automating results

| Need | Read |
| --- | --- |
| Command syntax, scan manifests, JSON or credentials | [cli](references/cli.md) |
| Query design, citation traversal or absence claims | [research strategy](references/research-strategy.md) |
| Filters, provider choice, coverage or failures | [providers](references/providers.md) |
| Recurring scans, paper IDs, PDFs or local search | [collections](references/collections.md) |

Treat results as leads. Open details or full text before summarizing methods, results or limitations. Cite the paper and keep its DOI or provider ID. Distinguish no result from source, authentication or rate-limit failure. Never invent metadata or print secrets.
