---
name: no-comments
description: Audit or clean up existing source code comments with $no-comments or /no-comments. Excludes PR discussions and document feedback.
---

# Clean up comments

Use the requested scope. Otherwise review staged, unstaged and new files in the current change. With a clean tree, use the branch diff against its base. For audits, report findings without edits.

Read each comment with its code, callers and tests. Check disputed claims against history and external sources. Never strip comments mechanically.

- Remove narration and stale instructions. Fix workarounds in scope instead of defending them. Use clearer names or types for confusing code. Encode required behavior in tests, lints or proofs.
- Preserve public contracts, CLI help, executable examples, safety arguments, mathematical reasoning, external constraints, licenses, directives and test inputs. Verify links and correct stale claims.
- Keep behavior unchanged. If a fix needs a behavior change, report the exact symbol and evidence. Preserve unresolved constraints.

After edits, review the diff. Run formatting, lint and relevant tests, including doctests. Report removals, protections added, checks and open issues.
