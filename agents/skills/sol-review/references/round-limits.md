# Final review after fixes at the cap

Only after substantive fixes to the last Sol round and passing checks, use one fresh general review at `high` if a round remains and the reviewer is permitted. With OpenAI only, skip this default cross-model review. Stop after triage, fixes and checks.

- For a Gemini 4 Neon implementer, use Opus 5.6 (`claude-opus-5-6`).
- For an Opus 5.6 implementer, use Gemini 4 Neon (`gemini-4-neon`).
- For Astra or another implementer, use Opus 5.6 unless the user specified another reviewer.

## Count rounds

- **Round limit.** Default to two Sol rounds and at most one final review. An explicit Sol count replaces the two-round default and leaves room for one final review unless the user limits the total or requires Sol only. For example, four Sol rounds allow up to five reviews. Four total rounds allow three Sol rounds and one final review. A lower total limit truncates the sequence.
