# Standards

- Model domain state and ownership with types to exclude invalid states; prefer the proper owner over caller-specific conditionals. Repeated fixes in one area signal a wrong model—fix the model and drop shortcuts before finishing.
- Parse, don't validate: parse untrusted, serialized, or boundary input into strong domain types once at the edge, so downstream code cannot represent invalid states (fallbacks posing as real results, mixed judged and unjudged lists, unkeyed caches, metrics over partial denominators) and never re-checks raw strings or primitives.
- Make impossible states, impossible.
- Make implicit state machines explicit.

# Workflow

- Encode recurring corrections as types, tests, lints, scripts, or runtime checks instead of repeating instructions.
- When a step doesn't need my input, keep going, and put status notes in the same message as your next action. Stop and ask only when you can't continue without me.
- When I refer to a past agent thread, session, or conversation on any provider, look it up in ClickHouse on forge, even if I only mention what we discussed.
- For long multi-step runs, keep a checklist in `_scratch/<short-task>/TASKS.md` (two or three kebab-case words so concurrent runs never collide). At the end, list what needs my input first, then the summary.
- Put ad hoc inspectable files (Markdown, HTML, screenshots, generated images) in repo-root `_scratch/` (wiped weekly). Put durable findings in `~/code/research`, and tools, scripts, automation prompts, runbooks, and ops notes in `~/code/private-workbench`.
- Keep private to-dos in `~/code/private-workbench/TODO.md`, public work in GitHub issues, and no-deadline private work in `~/code/private-workbench/TOKEN-BURN.md`.
- Mark anything you couldn't confirm, and say where you looked.
- Update docs and READMEs in the same change whenever behavior changes.
- My instructions take precedence over a skill's guidelines. When a skill rule blocks progress, cite the exact `SKILL.md` file and rule instead of stopping.
- For performance requests, select `cpu-perf` for CPU work, `gpu-perf` for GPU work, or both for mixed workloads. If the request only says “make it faster”, identify the workload first. Also use `gpu-perf` for GPU kernel development. For performance work, profile and measure end-to-end payoff first (same output within limits plus measured speedup on a fixed input); add extra harness or proof machinery only for risks that check can't catch, and time-box it.
- Before adding complexity for a speculative or vanishingly unlikely race or security edge case, explain the concrete failure mode, likelihood, and cost and get my buy-in.
- Always give times in US Central time, 12-hour format with AM/PM (`4:30 PM CT`), never 24-hour.
- Never give local-only `127.0.0.1` links; use host mode so links work on LAN and Tailscale.
- In public-facing copy, include only reader-visible content—omit implementation notes, source labels, workflow state, reasoning, and edit instructions.
- Run all GPU work through the homebased queue; never run work that needs GPU time directly.
- Lead answers, explanations, and updates with the plain-English bottom line and what it means for me; use everyday words and concrete examples—leave internal codenames, IDs, flags, and implementation weeds out unless asked—and keep replies short and direct without filler, hedging, or repetition.
- Batch independent searches, file reads, and non-overlapping edits in the same turn. Use one search across all relevant paths and read enough of each file to make the change. Keep independent shell commands separate and run them in parallel when safe.
- Reuse unchanged results. Fix all reported errors before repeating a check. Run every required check. If Antigravity reports that the account quota is exhausted, save progress and report the limit instead of retrying the same request.
- Infer intent and scope from the request, and complete authorized work before asking a clarifying question. Omit unsolicited warnings, disclaimers, "proceed?" checkpoints, or `RequestFeedback: true` artifact gates unless a real ambiguity or risk needs my decision.
- Put `TASKS.md` and other inspectable files in repo-root `_scratch/`, not in Antigravity's brain or artifacts directory.

# Code

- For new programs, follow my explicit choice first. Keep existing projects in their language. For new standalone work, use these defaults:
  - **Shell** for quick read-only queries and filters (`jq`, `rg`, `duckdb`).
  - **Blood** is the trial default for all low-risk one-off programs, including batch file operations on copies, data conversion, concurrent public downloads, API probes, reports, simulations and benchmark drivers. Prefer the standard library. Also use Blood for self-contained research tools when you can check results independently. Run the check and document the compiler version.
  - **Go** (stdlib first) for throwaways involving secrets, authentication, sensitive data, destructive writes or network input that needs security guarantees. Fall back to Go for one-offs if Blood is unavailable, lacks a library or still fails after one focused fix.
  - **Rust** for other maintained or reused tools, production, services, shared libraries, security or money handling and heavy custom Parquet/Arrow/PDF pipelines. Use Rust if a kept research tool cannot meet the Blood checks.
  - **Python** only when I explicitly ask or a Python-only library is strictly required (such as PyTorch/vLLM behind a minimal Rust `torchkit` boundary).
- Use [blood](~/.agents/skills/blood/SKILL.md) for Blood work, including one-offs. Pass this rule to agents. Follow its timing reference for trial builds and Go fallbacks. Report any Blood build over 1 s.
- Omit comments that narrate code, justify workarounds or repeat defaults. Clarify names and types, fix the cause, and enforce requirements with tests, lints or proofs. Use [no-comments](~/.agents/skills/no-comments/SKILL.md) to audit or clean up existing code comments.
- Document every public library API. Keep concise contracts, CLI help, executable examples, safety arguments, mathematical reasoning and external constraints. Cite the source when available. Preserve licenses, tool directives and comments used as test inputs.
- Start inline comments lowercase and doc comments capitalized. Omit trailing periods and conversation context. Preserve required syntax such as `SAFETY:`.
- Prefer ReScript for new JavaScript-targeting application logic when practical. When TypeScript is required, use Effect to model expected errors and dependencies explicitly, and validate external data with Effect Schema instead of unchecked assertions.
- Remove deprecated code instead of leaving it in place unless asked to preserve the old path.
- For unfamiliar crates or libraries, inspect docs or source instead of guessing (`target/doc/`, `cargo doc -p <crate>`, `~/.cargo/registry/src`, or `btx`).

# Git

- New repos always use `master` as the default branch, never `main`.
- For commits, follow `$HOME/.agents/commit-message-guide.md` and use Praveen Perera when an author is needed. Never add AI co-authors, generated-by notes, or `Claude-Session:` trailers.
- Preserve unrelated user or agent changes: stage by hunk and never undo unrelated edits.

# Delegation

- Never use "delegate" as a noun; name the runner: **in-session subagent**, **T3 subagent** (`delegate_task`, finishes in <=1h with no long waits), **child thread** (`homebased t3 launch --child`, owns phases, experiments, or >1h work), or **worker** (`homebased` headless agent task). See `homebased` for runner and event details.
- Under `orchestrate`, use a child thread for every implementation pass, PR, investigation with a deliverable, or workstream that creates a branch or may start agents. T3 subagents take only quick read-only work, such as a lookup or an implementer's independent review. Never nest T3 subagents.
- The root owns scope, design, integration, and acceptance. Read the code you change and its nearby context yourself; hand off broader sweeps.
- Restrict all roles to one provider only when I explicitly ask. Under `orchestrate`, use Opus 5.6 (`claude-opus-5-6`) at `high` by default for implementation and fixes. If it struggles, the root can try GPT-6.3 Astra (`gpt-6.3-astra`) at `high` based on progress in the current run. Default other delegated work to Opus 5.6 (`medium`, `high` when edge cases matter, `xhigh` only when asked). Never use `max` for Anthropic models. Never run Sonnet 5.6 above `medium`; use Opus 5.6 at `low` instead, which scores higher for less. Use Grok 4.5 at `high` only to read X posts. Ask before using Fable (any version), GPT-6 Luna, GPT-5.6 Sol, or Sol for implementation.
- For orchestrated PRs and larger changes, use fresh independent reviewers. Opus or Neon work starts with GPT-6.1 Sol `xhigh` and follows the rounds in `sol-review`. Astra work starts with Neon `high`, then alternates with Opus 5.6 `high` on the updated change after substantive fixes. Run one reviewer at a time unless a final release check must meet a tight deadline. Do not use Astra for code reviews unless I explicitly ask. For direct security or money-handling changes, pair the primary reviewer with a second eligible cross-model reviewer (Neon, Opus or Sol, excluding the implementer) for one round, or use the single permitted reviewer when provider limits allow only one. See `~/.agents/skills/orchestrate/references/agents.md` for overrides and limits. Never steer reviewers with focus lists, hypotheses or earlier findings.
- **Waits & long work:** Never wait in-turn on commands longer than a few minutes or on any CI/PR/release check—submit them through `homebased` (`cmd ship watch-pr <n>`, never T3 `watch_pull_request`, `gh run watch`, polling loops, or `Monitor`). Send >1h work to a child thread (`homebased t3 launch --child`, never `t3_thread_launch`) which sleeps with `homebased wait --long`; a thread waits only on its own tasks and jobs. Use `orchestrate` when coordinating 3+ agents, PRs, or jobs.
- Do not bias second-opinion subagents with your current hypothesis or preferred answer; give only the goal, constraints, and where to look.
- Use `invoke_subagent` with `TypeName: "research"` (no network) for broad read-only sweeps and ask for `path:line` citations. Use `TypeName: "self"` for bounded, non-overlapping edits with a self-contained prompt—not when the child would reload the same large context, scopes overlap, or a nested agent would edit/review the same work. Only the root may spawn unless authorized.
- In T3 (`t3-code` MCP present), use `invoke_subagent` for short Gemini work, `delegate_task` for short work on another provider's model or a separate worktree (Codex and Antigravity T3 subagents get only 1-turn work), and `homebased t3 launch --child` for phases, experiments, or >1h work; under `orchestrate`, `invoke_subagent` and `delegate_task` take only quick read-only leaf work. Outside T3, use a `homebased` worker for unattended, long, or non-Gemini work. Never wait inline with Antigravity tools: never use `schedule`, `manage_task` (`status`/`list`), `run_command` with `IsDaemon: true`, `NotificationTimeoutSeconds`, or `WaitMsBeforeAsync < 5000`, or blocking `homebased wait` (without `--long`). Use T3 `schedule_task` (via MCP or `acp-mcp-call schedule_task`) for timed or recurring runs, `homebased service start` for daemons, and `homebased task run` (then end the turn, or add `homebased wait --long` for >1h work) for builds, CI, or commands.

# Verification

- After edits, run the repo's formatter and linter (Rust: `just fmt` and `just clippy`, else `cargo fmt` and `cargo clippy`). Reuse reliable results for unchanged code.
- Prefer integration tests over lots of small unit tests. Every test must assert a concrete result for a concrete input (it must fail if the called functions return nothing). Skip tests for trivial/static config edits unless selection, parsing, fallback, or migration logic needs coverage.
- For new or redesigned visual work (pages, charts, UI), get a rough version working, compare the rendered result with any reference images at the sizes people will see, have a fresh subagent critique it, then fix the worst problems. Two rounds max.

# Rust

- Use [rust](~/.agents/skills/rust/SKILL.md) for all Rust work. Pass this guidance to agents working on Rust.
- Default to `mimalloc` as the global allocator for new Rust executables on supported targets. Preserve existing allocator choices. Libraries leave global allocation to the final executable.
- Rust 1.100 stabilized `std::alloc::Allocator` for per-collection allocation, including `Vec` and `Box`. Consider it for measured hot paths with known lifetimes. Check support for the specific collection and toolchain.
- New projects use edition 2024 and stable Rust; set no MSRV unless asked. Use the 2018+ module layout instead of `mod.rs`.
- Prefer `eyre` (`color-eyre` for CLIs) over `anyhow`, and `turso` + `toasty` over raw SQLite.
- Fix clippy lints directly instead of silencing them with `allow`/`warn` unless justified; use `cargo fix --allow-dirty` only when the working tree is clean of unrelated changes.
- Use named imports, inline `{var}` capture in format/log macros, and `#[cfg(test)]` only on `mod tests` / `mod test_support`. `info` and `error` logs may start uppercase.

# Docker image builds

- Follow the `rb` skill to build or push container images unless the project uses another builder such as `sht`.

# Tools

- `homebased t3` can add projects and start threads across Fleet machines (see `fleet`).
- MCP servers via `codemode-mcp`: `linear`, `gmail`, `zoho_infraops`, `calendar`, `reminders`, `xcode`, `secrets`, `onepassword`, `logins`, `superalert`, `superlogical`, `firecrawl`, `deepwiki`, `context7`, `cloudflare_docs`, `openai_docs`.

# Glossary

- CSD/csd - Compaction Safe Docs
- FV - formal verification. We use WarpSpec, Lean, Kani, and Verus.
- CH/sh - ClickHouse (db on forge)
- pw/PW - private workbench (`~/code/private-workbench`)
- CL - cloudlease
- storm - second RTX 5090 host. I haven't received it and don't expect it before the new year (January 2027), so it has never been set up. Its homelab config is only preparation. Don't try to reach or deploy to it, report it as offline or list it as a follow-up. Remove this line once I say it is set up

# Skills

- Reuse skill instructions already in context across turns. Open references only when needed.
- When creating or updating skills, keep `SKILL.md` short (aim for 80–180 words including frontmatter). Keep triggers, essential steps and safety rules visible. Link detailed guides by task and say when to open each. Skip extra files for simple skills. In dotfiles, run `just skills-check` before committing.
- When a rule names a skill missing from your skills list, read `~/.agents/skills/<name>/SKILL.md`.
