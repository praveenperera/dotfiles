# Dotfiles Skills, Rules & Hooks Eval Harness

Reproducible evaluation harness for `agents/skills/`, `claude/settings.json`, `antigravity/hooks.json`, and `cmd hook` guards, mined from Forge ClickHouse `chat` failure logs and `~/code/research/agents/review-escapes/README.md`.

## Split discipline

- **`train.json`** — iteration split for developing hooks, rules, and skill descriptions.
- **`holdout.json`** — strictly disjoint held-out validation split. Do not tune prompts, regexes, or rules directly against `holdout.json`; verify once after changes pass `train.json` so overfitting is caught.

## Running

```bash
# Offline deterministic gate ($0, <100ms): hook precision/recall on train + holdout + config audit
just skills-eval

# Inspect one split or emit machine-readable JSON
just skills-eval --split train
just skills-eval --split holdout --json
```

### Optional live model routing evals (account safety)

Live model evals (`--model-cli claude` or `--model-cli codex`) invoke **only** the official `claude -p` or `codex exec` binaries inheriting the shell's configured CLIProxyAPI environment so ClickHouse `chat` retains every session. Never send raw HTTP requests to CLIProxyAPI, and never pass `--ephemeral` or `--no-session-persistence`.
