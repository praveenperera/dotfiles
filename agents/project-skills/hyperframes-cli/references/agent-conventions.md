# Agent conventions

## Agent conventions

- Prefer `--json` when a command offers it. Server modes do not offer general JSON output; `render --json` applies only to batch progress.
- JSON output redacts home-directory paths to the literal `$HOME`, making it suitable for agent contexts and bug reports.
- In non-TTY mode, `init` requires `--example`. `--skip-skills` is temporarily ignored; set `HYPERFRAMES_SKIP_SKILLS=1` to opt out in CI or tests.
- Gate `doctor --json` on the payload's `ok` field because the command exits zero even when checks fail.
- Use `render --strict` to fail on lint errors, `--strict-all` to fail on warnings, and `--strict-variables` to reject undeclared or mistyped variable overrides.
- After render exit zero, verify `[ -s "$OUTPUT" ]`; for long outputs, also inspect duration with `ffprobe`.
- When the user refers to a selected Studio element, run `npx hyperframes preview --context --json --context-fields selection`. Use the returned `selection.target.hfId` or `selector` and `selection.sourceFile`; if the error code is `no-selection`, ask the user to select the element and retry.
- Keep Studio context compact with `--context-fields selection`, `lint`, or `selection,lint`. Use `--context-detail full` only when styles or editable text metadata are necessary.

## Cross-skill hand-offs

- For Tailwind projects created with `init --tailwind`, use the `hyperframes-core` Tailwind reference before editing classes or theme tokens.
- For registry blocks and components, use `hyperframes-registry` for install paths and wiring.
- For voice, captions, transcription, or background removal, use `media-use`.
- For `--variables`, declare the schema with `data-composition-variables`; use `hyperframes-core` for the domain model.
