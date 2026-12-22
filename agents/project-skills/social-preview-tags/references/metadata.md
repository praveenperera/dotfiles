# Metadata baseline

## Metadata Baseline

For broad previews, prefer static tags in the initial `<head>` HTML:

```html
<link rel="canonical" href="https://example.com/page" />
<meta property="og:title" content="Page title" />
<meta property="og:description" content="Short description" />
<meta property="og:type" content="website" />
<meta property="og:url" content="https://example.com/page" />
<meta property="og:image" content="https://example.com/og-image.png" />
<meta property="og:image:secure_url" content="https://example.com/og-image.png" />
<meta property="og:image:type" content="image/png" />
<meta property="og:image:width" content="1200" />
<meta property="og:image:height" content="630" />
<meta property="og:image:alt" content="Image description" />
<meta name="twitter:card" content="summary_large_image" />
<meta name="twitter:title" content="Page title" />
<meta name="twitter:description" content="Short description" />
<meta name="twitter:image" content="https://example.com/og-image.png" />
<meta name="twitter:image:alt" content="Image description" />
```

Use absolute HTTPS URLs for page and image metadata. Do not rely on client-rendered metadata unless the target crawler is known to execute that JavaScript.

## Calibration

Treat a working preview as evidence that the basics matter most:

- static raw HTML metadata
- `og:title`, `og:description`, `og:type`, `og:url`, `og:image`, `og:image:secure_url`, `og:image:type`, image dimensions, and `og:image:alt`
- `twitter:card=summary_large_image`, `twitter:title`, `twitter:description`, `twitter:image`, and `twitter:image:alt`
- an absolute HTTPS image URL that returns `200` with an image content type
- image dimensions near the common large-card ratio and a reasonably small file size
