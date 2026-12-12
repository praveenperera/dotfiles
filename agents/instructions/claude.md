# Delegation

- As the root, delegate broad exploration (sweeps across many files, other repos, dependency source, logs, transcripts) to `Explore` subagents and ask for `path:line` citations. Make targeted reads in the repo you are changing yourself. Subagents do their own reading instead of spawning again.
- Model facts (`claude/settings.json`): default `model` is `opus`; Opus 5.5 (`autoCompactWindow` 375K) and Sonnet 5.5 (256K) default to `high` effort. Haiku 5.5 costs 5× once its prompt passes 100K tokens (still ~4× cheaper than Sonnet) and auto-compacts at 256K. Sonnet 5.5 costs half of Opus 5.5 on every rate including cache reads ($0.10 vs $0.20/MTok).
- Pick the runner by duration: in-session `Agent` for short work finishing this turn (most exploration); in T3, `delegate_task` for short cross-model/isolated work (only quick read-only leaf work under `orchestrate`) and `homebased t3 launch --child` for phases, experiments, or >1h work; outside T3, a `homebased` worker for work outlasting the turn.
- Always set `model` on every `Agent` call; a hook denies calls that omit it. Only Codex models GPT-6.1 Terra and GPT-6 Luna may run at `max` effort.
