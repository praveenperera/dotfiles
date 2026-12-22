---
name: smrze-youtube-transcripts
description: Fetch, create, save, inspect, or summarize YouTube transcripts from video URLs with `smrze t` or `smrze transcript`.
---

# YouTube transcripts

Confirm the input is a YouTube URL and always quote it, because shells interpret `&`, `?` and `=`:

```sh
smrze t --quiet --no-timestamps "https://www.youtube.com/watch?v=VIDEO_ID"
```

`smrze transcript` is the long form. Use stdout for a quick look. To save, pass an output directory; the file is `transcript.txt` inside it. Read that file before summarizing or quoting:

```sh
mkdir -p _scratch/youtube-transcripts
smrze t --quiet --no-timestamps --output _scratch/youtube-transcripts "https://www.youtube.com/watch?v=VIDEO_ID"
```

Keep ad hoc transcripts in the repo-root `_scratch/` unless told otherwise.

- Drop `--no-timestamps` only when the user wants timestamps or speaker labels.
- `--force` recomputes instead of using the cache. Use it only when asked.
- `--format json` gives structured data for further processing.
- `--mode word` gives word-level output, only when useful.
- `--open` opens the saved transcript and requires `--output`.
