---
name: ship
description: "On /ship, $ship, or a direct request to ship current work, use cmd ship plan to run the repo's configured steps."
argument-hint: "[? | confirm | +step | -step | only step... | high | minor | major]"
---

# Ship

`/ship` finishes the current work with this repository's configured steps in [repos.toml](repos.toml). Never add, drop or reorder a step the resolver did not plan.

1. From the repository root, run `cmd ship plan --task <branch-or-slug> -- "$ARGUMENTS"`. Read [resolve](references/resolve.md) for the plan message, plain-English requests, errors, fallback repositories and waits.
2. Show the plan and concrete actions, then start in the same turn. Ask first on `confirm`, a fallback or anything unclear.
3. Record what this run creates per [clean and settle](references/clean-settle.md).
4. Run steps in order, reading each one's guide first. On failure, stop, report the output, stop processes this run started, and skip settling and worktree or branch cleanup.

| Step | Guide |
| --- | --- |
| commit, push, pr | [commit-push-pr](references/commit-push-pr.md) |
| greptile, merge | [greptile-merge](references/greptile-merge.md) |
| deploy, publish | [deploy](references/deploy.md) |
| clean, settle | [clean-settle](references/clean-settle.md) |
| `?` status | [status](references/status.md), changing nothing |
| edit defaults | [config](references/config.md) |

### sol

Read [sol](references/sol.md). It covers review reuse and the [Codex CLI](../../references/codex-cli.md) route.

## Authorization

A direct ship request authorizes every step in the resolved plan, including merge, deploy and publish, once questions are answered and any `confirm` go-ahead is given, also in away mode. It never authorizes force-push, history rewrite, `--no-verify`, unplanned steps or deleting anything this run did not create.

## Report

Lead with what needs the user. Then give the plan line, each step's result and evidence (commit, PR URL, Greptile score, release or deploy check), what clean removed and kept, and where notes moved.
