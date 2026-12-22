# Scans, identifiers and the local library

## Paper identifiers

Prefer DOI for cross-provider work. Preserve provider prefixes when ambiguity matters.
Unified paper lookup detects DOI, S2 ID, OA work ID, arXiv ID, and ChinaRxiv ID. Accepted
ChinaRxiv forms in the current implementation include `chinaxiv-202606.00025`, the bare
`202606.00025`, and an `https://chinaxiv.org/abs/...` URL.

Top-level download resolves DOI-backed DOI/S2/OA/arXiv identifiers before adding a paper to
the local library. Current ChinaRxiv records do not expose a DOI to that downloader; use
`aps paper <id>` to obtain source/PDF URLs and explain this limitation.

## Repeatable scans

Use a scan when the user wants recurring discovery rather than an ad hoc query:

```bash
aps scan \
  --manifest scans/topic.json \
  --from-date 2026-07-01 \
  --to-date 2026-07-13 \
  --seen-file .cache/aps/topic-seen.json \
  -F json
```

The date window is inclusive. The manifest and seen-state are versioned JSON. Reuse the same
seen file for incremental scans; choose a different file for an independent history. `aps`
creates a missing seen file and atomically updates it after successful output. Do not hand-edit
seen-state unless repairing it deliberately.

## Local library

Use `aps lib search` for already-downloaded papers:

- `hybrid` (default): normal concept-plus-keyword questions
- `fts`: exact names, phrases, or identifiers
- `semantic`: paraphrases and vocabulary mismatch

Search without tags first; add tag filters only when unrelated material overwhelms results.
Use `aps lib read <doi>` for full context after passage search identifies a candidate. Keep
local-library claims separate from remote search claims: a missing local hit only means the
paper is absent from the downloaded/indexed corpus.
