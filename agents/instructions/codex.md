# Workflow

- NEVER USE THE RESET USAGE TOOL. NEVER RESET USAGE.
- Infer intent and scope from the request, complete authorized work before asking a clarifying question, and omit unsolicited warnings, disclaimers, or approval flows.

# Delegation

- Default to a worker (`$homebased`) outside T3 for self-contained unattended work or any non-Codex model. In T3 (`t3-code` MCP present), use a T3 subagent (`delegate_task`) for short work on any model (only quick read-only leaf work under `orchestrate`) and a child thread (`homebased t3 launch --child`) for phases, experiments, or >1h work.
- A Codex subagent gets only work that finishes inside one turn. Use `fork_turns="none"` by default with a self-contained prompt (`fork_turns="all"` only when explicitly requested).
- Spawn a native subagent only for narrow, non-overlapping scopes that finish in this turn—not when the child would reload the same large context, scopes overlap, this thread already has the files, or a nested agent would edit/review the same work. Only the root may spawn unless authorized.

# Verification

- Start with the cheapest check that can catch the specific failure. Run the required broader checks before finishing.
- When a bug class recurs, identify the invariant and enforce it with types, a property test, a differential test or a formal model.
