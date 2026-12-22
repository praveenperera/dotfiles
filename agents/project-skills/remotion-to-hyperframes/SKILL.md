---
name: remotion-to-hyperframes
description: 'Port an existing Remotion (React) composition''s source to HyperFrames HTML. Use ONLY on an explicit ask to port/convert/migrate/translate a Remotion source - one-way, Remotion-only. A passing Remotion mention, reference-only code, or "make something like my Remotion video" is a fresh build (/general-video). Unclear → /hyperframes.'
---

# Remotion to HyperFrames

Use the installed workflow. Set `HYPERFRAMES_SKIP_SKILLS=1` for `hyperframes init` to preserve the managed skills. For missing skills see [installation](../hyperframes/references/install-and-update.md).

Use this only when the user explicitly asks to port Remotion source. New work goes to `/general-video`. Reverse exports and non-Remotion sources are not supported. When unsure, read [scope](references/scope.md) or `/hyperframes`.

1. [Lint the source](references/source-lint.md) with `scripts/lint_source.py`. If a blocker fires, stop and give the [escape-hatch](references/escape-hatch.md) recommendation.
2. [Plan and translate](references/translation-workflow.md). Start from the [API map](references/api-map.md), then load only the topics the source uses.
3. [Validate](references/validation-workflow.md) by rendering both versions and comparing SSIM. Never skip this: a port that looks right can still be measurably wrong. Both renders must use the same pixel format.
4. Record anything that did not translate cleanly in `TRANSLATION_NOTES.md`, using the [limitations format](references/limitations.md).

Read the [evaluation guide](references/eval.md) for thresholds. After editing this skill's references, run `./assets/test-corpus/run.sh`.
