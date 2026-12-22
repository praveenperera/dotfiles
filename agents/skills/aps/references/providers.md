# Providers and filters

## Unified search

Run a focused unified search first:

```bash
aps search "retrieval augmented generation evaluation" --since 2024
```

Unified search merges Semantic Scholar (S2), OpenAlex (OA), and ChinaRxiv. ChinaRxiv is a
source inside unified commands, not an `aps chinarxiv` command. By default, preprints remain
eligible. When supported by the installed binary, `--skip-preprint` (and its documented
aliases) excludes ChinaRxiv plus arXiv-like S2/OA records.

Do not claim that every filter applies equally to every source. In the current implementation:

- year/since filters can constrain all three search sources
- citation filters apply to S2/OA; a positive minimum-citation filter omits ChinaRxiv
- open-access filtering maps to source-specific availability signals
- unified ranking and deduplication can hide provider ordering

If the installed `aps search --help` lacks a required unified option, report the mismatch and
use available backend commands rather than pretending the option worked.

## Provider capabilities

| Need | Command | Why |
| --- | --- | --- |
| broad discovery | `aps search` | merged S2/OA/ChinaRxiv results |
| similar papers | `aps s2 recommend` | S2 recommendation graph/model |
| passage search | `aps s2 snippets` | S2ORC snippets |
| title match | `aps s2 match` | S2 title matching |
| venue/publication type | `aps s2 search` | S2-specific filters |
| institution/source/topic/raw filters | `aps oa search` | OA structured filters |
| institutions or topics | `aps oa institutions`, `aps oa topics` | OA entities |
| aggregations | `aps oa group-by` | OA group-by endpoint |
| ChinaRxiv paper detail | `aps paper <china-id>` | unified lookup only |

Unified citations, references, and authors combine S2 and OA; ChinaRxiv does not supply those
unified graph/author results. Use more than one provider when ranking or coverage matters,
because corpus coverage, metadata, identifiers, and citation counts differ.

## Authentication and failures

Run `aps status` before diagnosing coverage or throttling. `aps login` persists available
credentials from the documented environment variables. Never print secret values. Provider
failure is not evidence of no literature; unified search can return partial results while
warning that one source failed. If all relevant sources fail, surface the error and next step.
