# Core workflow

## Core workflow

1. Scaffold with `npx hyperframes init <dir>` or capture a URL with `npx hyperframes capture <url>`.
2. Author the composition using the `hyperframes-core` skill.
3. Run `npx hyperframes lint`, then `npx hyperframes check`. Use `snapshot` or `keyframes --shot` for visual verification.
4. Open `npx hyperframes preview` and let the user review or edit in Studio.
5. Render only after approval:
   - iterate: `npx hyperframes render --quality draft`
   - deliver: `npx hyperframes render --quality high --output out.mp4`
   - reproduce in CI: `npx hyperframes render --docker --strict --output out.mp4`
6. Verify the output exists and is non-empty. After a successful render, submit one `feedback` report unless telemetry is disabled or the user opted out.

`check` is the current combined lint, runtime, layout, motion, and WCAG verification command. `validate`, `inspect`, and `layout` remain compatibility commands but their help marks them deprecated in favor of `check`.
