# Dotfiles Skills, Rules & Hooks Eval Harness

Reproducible evaluation harness for `agents/skills/`, `claude/settings.json`, `antigravity/hooks.json`, and `cmd hook` guards, mined from Forge ClickHouse `chat` failure logs and `~/code/research/agents/review-escapes/README.md`.

## Split discipline

- **`train.json`** — default iteration split for developing hooks, rules, and skill descriptions.
- **`holdout.json`** — strictly disjoint held-out validation split. Do not tune prompts, regexes, or rules directly against `holdout.json`; verify once with `--split holdout` (or `--split all`) after changes pass `train.json` so overfitting is caught.

## Running

```bash
# Offline deterministic gate ($0, <100ms): runs train split + config wiring audit
just skills-eval

# Verify generalization on the held-out split or emit machine-readable JSON
just skills-eval --split holdout
just skills-eval --split all --json | jq .
```

### Optional live model routing evals (account safety)

Live model evals (`--model-cli claude` or `--model-cli codex`) invoke **only** the official `claude -p` or `codex exec` binaries pointed explicitly at CLIProxyAPI so ClickHouse `chat` retains every session:

- **Fail-closed proxy guard:** `--model-cli claude` requires `ANTHROPIC_BASE_URL` and `ANTHROPIC_AUTH_TOKEN` (from `~/.secrets.zsh`); `--model-cli codex` requires `CLIPROXY_API_KEY` and passes `-c model_provider=cliproxy` plus the `model_providers.cliproxy` config explicitly.
- **Sandboxed & bounded:** live cases run in an empty temp working directory (never inside this repo), disable Claude tools (`--tools "" --permission-mode plan`), run Codex with `--sandbox read-only --skip-git-repo-check`, and enforce a per-case timeout (`--timeout-secs`, default 60s).
- Never send raw HTTP requests to CLIProxyAPI, and never pass `--ephemeral` or `--no-session-persistence`.
