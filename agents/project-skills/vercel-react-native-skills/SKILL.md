---
name: vercel-react-native-skills
description:
  React Native and Expo best practices for building performant mobile apps. Use
  when building React Native components, optimizing list performance,
  implementing animations, or working with native modules. Triggers on tasks
  involving React Native, Expo, mobile performance, or native platform APIs.
license: MIT
metadata:
  author: vercel
  version: '1.0.0'
---

# React Native skills

Work in impact order, and apply only what fits the task:

1. Lists (`list-performance-`): critical
2. Animation (`animation-`), navigation (`navigation-`) and UI (`ui-`): high
3. State (`react-state-`, `react-compiler-`), rendering (`rendering-`) and monorepos (`monorepo-`): medium
4. Configuration (`fonts-`, `imports-`, `js-`): low

Find relevant rules in the [rule index](references/rule-index.md), then read only those files at `rules/<rule-name>.md`. Each explains the reason and shows wrong and right code.

Two rules prevent crashes: put all text inside `Text` ([rule](rules/rendering-text-in-text-component.md)), and don't conditionally render with a falsy `&&` ([rule](rules/rendering-no-falsy-and.md)).

Open the [full compiled guide](AGENTS.md) only for a broad audit.
