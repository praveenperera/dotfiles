# Agent instructions

`claude/CLAUDE.md` (Claude Code), `agents/AGENTS.md` (Codex and OpenCode) and `agents/GEMINI.md` (Gemini Neon in Antigravity) are generated from the fragments in this directory. Edit the fragments, never the generated files.

- `common.md` holds the rules for every client.
- `claude.md`, `codex.md` and `gemini.md` hold the rules that only make sense for one client.

Each fragment is plain Markdown made of `# ` sections. A client section with the same heading as a common section adds its bullets to the end of that section; any other client section comes after the common ones.

After an edit, run from anywhere in this checkout:

```bash
cmd rules render   # or `cmd ru render`: rewrite the generated files
cmd rules check    # fail if any generated file differs from a fresh render
```

`cmd bootstrap` and `cmd config` warn, naming each stale file, when a generated file differs from a fresh render, then carry on linking. `cargo test` in `cmd/` fails on the same drift in the checked-in files.

## Antigravity

`cmd config` links `agents/GEMINI.md` as `GEMINI.md` and `antigravity/hooks.json` as `hooks.json`, and writes a `skills.json` that exposes `~/.agents/skills` by absolute path, into `~/.gemini/config/` for the standalone Antigravity CLI. It does the same in `config/` under every instance dir in `~/.t3/userdata/providers/antigravity/`. T3 starts Antigravity with `--gemini-dir` set to that instance dir, which replaces `~/.gemini`, so rerun `cmd config` after T3 creates a new Antigravity provider instance.

The Gemini workflow groups independent tool calls in one turn and stops retries when the account quota runs out. Keep shell commands simple. [Antigravity issue 1886](https://github.com/google-antigravity/antigravity-cli/issues/1886) reports more safety checks for chained commands. These instructions can reduce repeated work. They cannot control how Google runs or bills safety checks.

## Writing skills

Use [Blood](../skills/blood/SKILL.md) as an example. Put the trigger in the description. Keep essential decisions and safety rules in the entry. Give each optional guide a specific reason to open it. A task that needs one recipe should not require reading the whole manual.

Aim for 80–180 words including frontmatter. Run `just skills-check` before committing. It includes `just skill-size` for both shared and project skills. The size check requires a working relative Markdown link to a local guide above 220 words and rejects entries above 375 words. It skips symlinks to skills managed in other repositories. Check the linked guides from the skill directory when moving content.

## Code comments

Use [no-comments](../skills/no-comments/SKILL.md) for existing code. Run `$no-comments audit src/` for findings only or `$no-comments clean up src/` to edit. Omit the path to use the current changes.
