---
name: ask-grok
description: Use the Grok CLI only to search, read, and summarize X.com (Twitter) posts, accounts, threads, and replies. The caller does all analysis.
---

# Ask Grok

Grok only searches and reads X. Prefer it over local web search for X. Never ask it to analyze, compare, review, read a repository or apply what it finds. Have it return posts or a short summary with post URLs, then do any analysis yourself.

Run it from a new empty temporary directory so it cannot read the repository, or submit through `homebased` when unattended or without direct network access:

```sh
grok -m grok-4.5 --effort high --always-approve \
  --disallowed-tools "search_replace,run_terminal_cmd" \
  --verbatim \
  -p "$(cat <<'GROK_PROMPT'
<prompt>
GROK_PROMPT
)"
```

- Pass the prompt with `-p` and the quoted here-document, or `--prompt-file <path>`. Headless mode ignores stdin.
- Keep `--always-approve`, which search needs without a TTY, and `--disallowed-tools`, which keeps the run read-only. Never add write tools.
- Include only the search and its constraints, with no repository context, paths or follow-up questions. Read [X search](references/x-search.md) for constraints and tool names.
- Return the answer faithfully as Grok's. If the command fails, report the error and never invent posts.
