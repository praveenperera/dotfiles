# Technical docs

Docs under `docs/` serve a reader who is using, configuring, or reproducing the project. Keep the detail they need to act: commands, flags, environment variables, requirements, limits, and failure behavior. Write plainly; skip the add-soul guide unless the user asks for voice.

- Describe how the project works now, not how it got there. Bugs fixed during development, intermediate wrong results, and superseded designs belong in commit history or a changelog.
- Put the method once. A reproduce or benchmark doc carries the hardware, builds, measurement logistics, and verification receipts in one place; other pages state results plainly and link to it instead of repeating the method on every number.
- Keep a version, date, or commit only when the reader needs it to reproduce something or to know which releases a statement covers.
- Use reference formatting where it helps lookup: tables for repeated fields, bold lead-ins for flags, config keys, and API entries, and headings that match what readers search for.
- Show the real command, config, or output rather than prose that paraphrases it.

Apply the catalog's lab-notebook provenance rules to every page except the reproduce doc.
