# Select the language boundary

Use ReScript for meaningful states, transitions, validation, persisted data, or transformations
when bindings remain small. Prefer the official `create-rescript-app` Vite/React template for
interactive UI. Keep framework-specific templates in their native language; ReScript can own
separate domain logic or React islands. Keep explicit or existing Rust Workers in Rust.

Use HTML/CSS for static pages and JavaScript for tiny snippets, configuration, or code that must
be pasted into an existing runtime. Choose JS/TS adapters when setup or bindings outweigh the
application logic. Do not use a fixed line-count threshold or exempt code merely because it uses
JSX, DOM APIs, regular expressions, typed arrays, or binary formats.

Read [frameworks-and-packages.md](frameworks-and-packages.md) when choosing a framework,
router, server boundary, or package. It owns Astro, Node, Worker, and package-specific choices.
Add a metaframework only when rendering, routing, content, or deployment requirements justify it.
