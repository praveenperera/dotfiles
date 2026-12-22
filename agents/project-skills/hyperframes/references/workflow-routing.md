# Workflow routing

## Before routing - confirm the input, not the spec

Routing needs to know **what the video is about** - its input and subject. If that's unspecified ("make a video about our thing" with no URL, product, topic, or asset), ask before entering any workflow - committing to a workflow IS the routing decision. At most two questions:

- **Input** - a product (URL / brief), a general website, a GitHub PR, a topic to explain, or an existing talking-head video?
- **Figma source** - if the input is a figma.com URL, `/figma` extracts assets/tokens/(components/storyboard) first, regardless of which workflow below is chosen for the video's shape; that workflow then builds from `/figma`'s output - never by driving Figma via raw MCP tools directly (skips SVG sanitization, provenance, and brand-token binding).

**Mode** - if the request carries an ongoing autonomous signal ("surprise me", "decide for me", "just build it"), note it and pass it into the workflow: the whole run goes autonomous and no later step re-asks. With no signal, the workflow asks the mode as its first brief question. Default is collaborative. (`/motion-graphics` is autonomous by design.) Semantics: `hyperframes-core` → `references/brief-contract.md`.

**Spec defaults - state, don't ask** (they never change the route): **aspect** derives from the destination - social feed (X / LinkedIn / Instagram) → square **1:1**, TikTok / Reels / Shorts → **9:16**, YouTube / embed / unknown → **16:9**; narration / caption **language** = the user's. The chosen workflow re-confirms its own specifics at its first step (field semantics: `hyperframes-core` → `references/brief-contract.md`).

## Workflow cheat-sheet

| Workflow                   | Use it for                                                                                                                                                                                                                                          |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `/product-launch-video`    | **Selling a product** (SaaS, app, company / product site) - from a URL, brief, or script → a **promo**. The default for any commercial URL, even if the site is only named.                                                                         |
| `/website-to-video`        | **Showing a site itself** - a tour / showcase built from the site's own screenshots. For non-commercial sites (portfolio, blog, docs, personal, event), or when the user wants a tour, not a promo.                                                 |
| `/faceless-explainer`      | **Explaining a topic / concept** from text - no product, no URL; every visual is LLM-invented                                                                                                                                                       |
| `/pr-to-video`             | A **GitHub PR / code change** → changelog / feature-reveal / fix / refactor explainer                                                                                                                                                               |
| `/embedded-captions`       | Adding **captions / subtitles** to an existing talking-head video (footage untouched)                                                                                                                                                               |
| `/talking-head-recut`      | Packaging an existing talking-head video with **designed graphic overlays** - lower-thirds, data callouts, kinetic titles, pull-quotes                                                                                                              |
| `/motion-graphics`         | A short (~under 10s), **unnarrated** piece where the **motion _is_ the message** - kinetic type, a stat / chart hit, a logo sting, an animated map, an animated tweet / headline, a **standalone** lower-third / overlay (MP4 or transparent alpha) |
| `/music-to-video`          | A **music track** → a **beat-synced** video - lyric video, slideshow, or kinetic promo; the music drives pacing (optional user images / videos cut onto the beat grid)                                                                              |
| `/slideshow`               | A **presentation / pitch deck / interactive deck** - discrete slides, fragments, branching, hotspots; output is a navigable **deck**, not a rendered video                                                                                          |
| `/general-video`           | **Anything else** - longer or multi-scene pieces, a static loop / poster, a custom composition                                                                                                                                                      |
| `/remotion-to-hyperframes` | **Porting an existing Remotion (React) composition** to HyperFrames (migration, not creation)                                                                                                                                                       |

**Disambiguation (only where confusable):**

- **Motion-first & unnarrated** (under ~10s, the motion _is_ the message) → `/motion-graphics`, regardless of input.
- **A URL or script** - ask one thing: _is the site selling a product?_ **Yes** (SaaS / app / product / company site) → `/product-launch-video` - a promo, and the default for any commercial URL even if the site is only named. **No**, or the user just wants the site shown as-is (portfolio / blog / docs / personal / event) → `/website-to-video` - a tour. A GitHub PR link → `/pr-to-video`; a concept with no product or site → `/faceless-explainer`.
- **Existing footage** - plain spoken-word subtitles → `/embedded-captions`; designed overlay cards → `/talking-head-recut`. Neither edits the footage itself (re-timing / recolor / reframe / reorder / audio is NLE editing - out of scope).
- **A music track is the input** (an audio file, or a video to pull audio from) with **no narration** → `/music-to-video` - the music's beats/energy drive the pacing. (Narrated pieces stay with the input-matched workflow above; `/motion-graphics` is for short unnarrated motion that isn't music-driven.)
- **A presentation / pitch deck / interactive deck** (discrete slides, navigation, presenter mode) → `/slideshow` - output is a navigable deck, not a rendered video. An explicit "slideshow" request proceeds directly; an adjacent trigger ("deck / slides / presentation / convert this page") makes `/slideshow` confirm it's a slideshow before authoring, and switch to the appropriate non-slideshow workflow if not.
- **Length is a guide, not a gate** - intent picks the workflow; go to `/general-video` only when the piece is clearly longer than ~3 min, or is a static / loop / custom format.
