---
name: wizard
description: Generate an interactive Bash wizard only for steps a person must do, such as provisioning infrastructure, setting up credentials or CI secrets, using third-party dashboards, or running migrations and cutovers.
---

# Wizard

Write a Bash script that walks a person through steps only they can do. [template.sh](template.sh) already handles progress, prompts, URLs, secrets and `.env` writes: author only its stages, and never edit the library above the `STAGES` marker.

1. Read the repo first. List every stage and captured value, and get the user to confirm them.
2. Write exact instructions for each stage. Never invent a UI step or command: check docs or ask.
3. Copy the template and write one `stage` per step. Use `ask_secret` for secrets and `confirm` before any irreversible action.
4. Check with `bash -n` and `shellcheck`, then trace it by reading. Do not run it end to end.

Treat the script as temporary unless the user wants a repeatable setup path in the repo.

Read [scope and journey](references/scope-and-journey.md) for steps 1-2, and [author and verify](references/author-and-verify.md) for steps 3-4.
