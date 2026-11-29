---
name: correct
description: Find mistakes agents keep repeating in a repository or workflow and enforce durable fixes—preferring architecture, types, lints/checks, and behavior tests over prose rules. Use when the user invokes $correct or /correct, or asks to reflect on repeated loops and prevent recurrences.
disable-model-invocation: true
---

# Correct

Find the mistakes agents keep repeating and prevent them at the highest level that works. Do not turn one-off issues into permanent rules.

Assume every future contributor is an agent that sees only the files it opened, copies the nearest example, and takes the shortest path that compiles.

## Find the mistake classes

Inspect the evidence before proposing fixes:

- current conversation, artifacts, and recent commits, reverts, and review comments
- local agent history for this workspace: Claude Code transcripts (`~/.claude/projects/`), Codex sessions (`~/.codex/sessions/`), and T3/Antigravity thread history (confirm the workspace matches before using a session)
- project `AGENTS.md`/`CLAUDE.md` and skill rules, especially rules the user had to restate after they were already written down
- comments explaining workarounds

Group mistakes into classes (a class counts once it happened twice, or once when an existing rule was violated). Repeated symptoms with one cause produce one fix; don't preserve a workaround when the underlying model or abstraction is wrong.

## Fix each class at the highest level that works

1. **Architecture:** Give state one owner and each task one supported way. Hide internals so the wrong import fails; replace hand-synced lists with one source of truth; delete dead paths an agent would copy.
2. **Types, lints, or checks:** Make invalid state unrepresentable, or add a lint/clippy/CI check whose error names the right API or file.
3. **Behavior tests:** Cover the failure with a concrete test (delete or rewrite any test that still passes if the called functions return nothing).
4. **Instructions/skills last:** Only for judgment calls nothing in code can enforce. Remove stale guidance that the new fix replaces.

## Apply and prove

- For repository fixes: fix the highest-impact classes now (one logical change each), prove each new check fails against a real past mistake, and run the repo's formatter, linter, and tests. Commit only when asked.
- For global skills or instructions: unless already authorized to edit them, present a compact proposal first. Remember global `CLAUDE.md`, `AGENTS.md`, and `GEMINI.md` are generated from `~/code/dotfiles/agents/instructions/` via `cmd instructions render`.

## Reply

Report:

- **Keep / Fixed:** each mistake class with evidence, the enforcement level chosen (and why a higher level didn't apply), and proof that the new check catches the past mistake
- **Drop:** one-off or already-covered issues intentionally not encoded
- **Next:** any remaining proposed changes needing approval
