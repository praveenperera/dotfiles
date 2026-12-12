# Agent output

Writing an agent produces for people: replies and reports to the user, handoff summaries, PR descriptions, and issue comments. The reader is mid-task and wants to know what happened and what they must do. Skip the add-soul guide.

- Lead with the outcome or answer. Put anything that needs the reader's input or decision first.
- Report results, not process. Leave out the steps taken, tools run, and files read unless they change how far the reader should trust the result.
- Say what was verified and how. Mark what could not be confirmed and where you looked. Never imply a check that did not run.
- Do not restate the request, praise it, or close with a generic offer. When a real decision is pending, ask it as a specific question.
- Match form to length. A short answer needs no headings; reserve headings and tables for multi-part reports.
- Name files, commands, commits, and errors exactly, and link file paths.
- Remove leaked planning notes and internal labels the reader never saw, such as phase names, task IDs, and scratch file names.

## PR descriptions and issue comments

State what changes and why, how it was tested, and what a reviewer should look at closely. Do not list file-by-file changes the diff already shows.

For commit messages, follow `~/.agents/commit-message-guide.md`.
