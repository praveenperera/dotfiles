# Write for the next decision

For a new file, start with the project name and scope. Use only sections that earn their place. Keep existing organization when updating.

- **Principles** state what to choose, under what conditions, and why. Include a concrete consequence or counterexample where scope could be misunderstood.
- **Trade-offs** say which concern wins in a specific conflict, what cost is accepted and when the decision changes. Use a global ranking only if the project has actually adopted one.
- **Invariants** state what must remain true and link to the type, check or test that enforces it when one exists.
- **Non-goals** record intentional exclusions that prevent recurring scope debates. An absent feature alone proves nothing.
- **Rationale** explains surprising commitments. Link to detailed decision records or measurements instead of copying them.

For example, if a project explicitly prioritizes offline access over freshness for saved articles, write “Open the saved copy immediately, even on a slow connection. Show when it was saved and refresh in the background.” This settles whether opening an article can wait for a network request. It says nothing about publishing edits.

Keep setup in README, agent workflow in AGENTS.md and measurable targets in GOALS.md or their existing equivalents. Link where needed. Avoid duplicating global standards unless the project makes a specific choice about their application.
