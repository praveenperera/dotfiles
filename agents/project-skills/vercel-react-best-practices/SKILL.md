---
name: vercel-react-best-practices
description: React and Next.js performance optimization guidelines from Vercel Engineering. This skill should be used when writing, reviewing, or refactoring React/Next.js code to ensure optimal performance patterns. Triggers on tasks involving React components, Next.js pages, data fetching, bundle optimization, or performance improvements.
license: MIT
metadata:
  author: vercel
  version: "1.0.0"
---

# Vercel React best practices

Work in impact order, and stop when remaining rules don't apply:

1. Waterfalls (`async-`) and bundle size (`bundle-`): critical
2. Server performance (`server-`): high
3. Client data fetching (`client-`): medium-high
4. Re-renders (`rerender-`) and rendering (`rendering-`): medium
5. JavaScript (`js-`) and advanced patterns (`advanced-`): low

Find relevant rules in the [rule index](references/rule-index.md), then read only those files at `rules/<rule-name>.md`. Each explains the reason and shows wrong and right code.

Always authenticate server actions like API routes ([rule](rules/server-auth-actions.md)), and never keep mutable request state at module level in RSC or SSR ([rule](rules/server-no-shared-module-state.md)).

Open the [full compiled guide](AGENTS.md) only for a broad audit.
