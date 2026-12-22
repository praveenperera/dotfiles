# Search the sources

## Anchor the question

Identify the exact files, symbols, behavior, change, or decision in question. If the target is vague, state your best reading from the conversation and proceed. Establish the mechanics with a focused code trace when they are unclear.

Build the anchor before searching wider: file paths and line ranges, key symbols, the last commits that touched the target from `git blame -L` and `git log --follow`, and pull request numbers from those commits.

## Sources

Start with source control, because it connects rationale to the change that shipped:

- current code, tests, and comments
- `git log`, `git blame`, commits, pull requests, and review threads through `gh`

Then search the records that can change the answer. Much of this user's rationale lives in agent conversations rather than in pull requests, so check agent history when the change was made with an agent:

- ClickHouse on forge first (queries in `~/code/homelab/chat-history/README.md`), then Claude Code transcripts (`~/.claude/projects/`), Codex sessions (`~/.codex/sessions/`), and T3/Antigravity history to fill gaps; match by workspace and commit date range, and confirm the session's working directory matches before using it
- plans and specs under the repository `_plans/` directory, notes in `~/code/research`, and ops notes in `~/code/private-workbench`
- issues and project trackers for product or operational pressure
- observability, error tracking, or analytics when the code reacts to a runtime signal or a number

A source that is unavailable is a gap. A relevant search with no result is a finding. Do not run a large sweep for a narrow question whose answer is already explicit in a commit or pull request.

For a broad question with several independent sources, send one read-only Opus 5.6 `high` investigator per source and keep the synthesis in the root. Give each investigator the anchor, the question, and the confidence tiers below.
