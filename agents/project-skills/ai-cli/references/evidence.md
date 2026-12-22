# Evidence and sources

15 rules for building CLIs that AI agents can use effectively, derived from research across clig.dev, the "Let Me Speak Freely?" paper (arXiv:2408.02442), the "How Do LLMs Fail In Agentic Scenarios?" paper (arXiv:2512.07497), and analysis of `gh`, `kubectl`, `aws`, `docker` CLI patterns.

## Why CLIs Beat curl for LLMs

- "Let Me Speak Freely?" showed **10-15% reasoning degradation** when forcing structured output (JSON) vs free-form generation - curl requires simultaneous URL/header/JSON/auth management
- 900-trace failure analysis found curl top failures: JSON escaping disasters, URL encoding errors, hallucinated endpoints, body/query param confusion
- CLIs are **20-50 tokens** per command vs **100-300 for equivalent curl** (up to 160x token reduction)
- "Human users adapt to CLI changes; AI agents fail catastrophically" - every output field, exit code, and flag is an API contract

## Gold Standard: What `gh` Does Right

- Auto format switching when piped vs terminal
- `gh api` gives raw API access with auth handled
- `--json field1,field2 --jq '...'` for inline filtering
- Extensions system for adding capabilities
- Every destructive operation has `--yes`

## Sources

- [Let Me Speak Freely?](https://arxiv.org/abs/2408.02442) - structured output degrades reasoning
- [How Do LLMs Fail In Agentic Scenarios?](https://arxiv.org/abs/2512.07497) - 900-trace failure analysis
- [Command Line Interface Guidelines](https://clig.dev/)
- [Writing CLI Tools That AI Agents Actually Want to Use](https://dev.to/uenyioha/writing-cli-tools-that-ai-agents-actually-want-to-use-39no)
- [Keep the Terminal Relevant: Patterns for AI Agent Driven CLIs](https://www.infoq.com/articles/ai-agent-cli/)
- [Scripting with GitHub CLI](https://github.blog/engineering/engineering-principles/scripting-with-github-cli/)
- [Why CLIs Outperform MCP for AI Agents](https://medium.com/codetodeploy/why-clis-outperform-mcp-for-ai-agents-and-how-to-build-your-own-cli-army-1b423a7be782)
