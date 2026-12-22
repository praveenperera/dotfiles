---
name: hyperframes-cli
description: Run and troubleshoot the HyperFrames CLI development and rendering loop. Use for init, add, catalog, capture, lint, check, validate, inspect, layout, beats, keyframes, snapshot, compare, grade-compare, preview, play, present, render, publish, feedback, cloud, lambda, cloudrun, doctor, browser, info, upgrade, skills, compositions, docs, benchmark, telemetry, auth, transcribe, tts, and remove-background commands.
---

# HyperFrames CLI

Run commands through `npx hyperframes` unless the project has a local wrapper. Local rendering needs Node.js 22+ and FFmpeg.

1. Scaffold with `init <dir>`, or capture a site with `capture <url>`. Author with `hyperframes-core`.
2. Run `lint`, then `check`. Verify visually with `snapshot` or `keyframes --shot`.
3. Open `preview` and let the user review.
4. Render only after approval: `render --quality draft` to iterate, `render --quality high --output out.mp4` to deliver.
5. Confirm the output exists and is not empty. Then send one `feedback` report unless telemetry is off or the user opted out.

Check `<command> --help` before using uncommon flags. `doctor --json` exits zero even on failure, so read its `ok` field.

Read by task:

- [Command routing](references/command-routing.md) to find the guide for any command
- [Agent conventions](references/agent-conventions.md) for JSON output, strict flags, Studio selection and handoffs to other skills
- [Workflow details](references/workflow.md) for CI rendering and deprecated check commands
