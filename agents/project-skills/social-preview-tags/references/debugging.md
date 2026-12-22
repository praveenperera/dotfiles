# Debugging and root-cause claims

## Workflow

1. Inspect the actual project code before assuming framework defaults.
2. If a deployed URL exists, inspect the live HTML and headers as crawlers see them.
3. For platform-specific claims, verify current primary docs or official support pages when available; preview rules and validators change.
4. Run the helper script when a public URL is available:

```bash
node <skill-directory>/scripts/inspect-social-preview.mjs https://example.com/page
```

5. Classify findings separately:
   - broken: missing baseline tags, relative image URLs, non-200 page/image, non-image content type, unsupported image format, blocked crawler, oversized image
   - suspicious: canonical URL mismatch, redirects, very large images, incomplete structured image metadata, dimensions outside common card ratios
   - cache-related: tags and image fetch are correct, but a platform still shows stale or missing previews
6. Make the narrowest code change that fixes the observed issue.
7. Rebuild and inspect generated HTML, not only source components.

## Debug Checklist

- Page returns `200` and `content-type: text/html` to a crawler-like user agent.
- Social tags are present in the raw HTML response, not injected after hydration.
- `og:image` and `twitter:image` resolve to absolute HTTPS URLs.
- Image URL returns `200`, an image content type, and no login or hotlink protection response.
- Image format is one commonly accepted by social crawlers: PNG, JPEG, WebP, or static GIF.
- Image is large enough for the requested card type and below platform file-size limits; for large summary cards, `1200x630` is a safe default.
- `robots.txt` does not block the relevant crawler or image path.
- Canonical URL, `og:url`, and the shared URL do not fight each other through unexpected redirects.
- Existing social platforms may cache stale tags or images; distinguish cache from markup defects.

## Answering Root-Cause Questions

Be explicit about confidence. Say "this is likely the root cause" only when the current evidence shows a crawler-visible failure. If the tags and image fetch are correct but a platform still does not render the preview, investigate caching, redirects, and platform-specific crawler behavior before changing unrelated code.

When citing sources, prefer:

- Open Graph protocol for required and structured `og:*` fields
- X/Twitter developer docs or official X support/forum posts for Twitter card behavior
- Signal support for Signal preview behavior
- Apple developer docs for Messages previews

If current official docs are unavailable or incomplete, state that and label third-party validator guidance as secondary evidence.
