---
name: social-preview-tags
description: Add, audit, or debug social link previews for Open Graph, Twitter/X cards, Signal, iMessage, Slack, and Discord. Covers og:image, twitter:image, crawler access, robots.txt, canonical URLs, and caching.
---

# Social preview tags

1. Inspect the project code. If a public URL exists, inspect its live HTML, headers and image:

   ```bash
   node <skill-directory>/scripts/inspect-social-preview.mjs https://example.com/page
   ```

2. Sort findings into broken, suspicious or cache-related, using the [debugging guide](references/debugging.md).
3. Make the narrowest fix, using the [metadata baseline](references/metadata.md). Put tags in the initial server-rendered `<head>`, with absolute HTTPS page and image URLs.
4. Rebuild and check the generated HTML, not only source components.

Verify platform-specific claims against current primary docs, and say when they are unavailable. Call something the likely root cause only when evidence shows a crawler-visible failure. If the tags and image are correct, investigate caching, redirects and crawler behavior before changing unrelated code.
