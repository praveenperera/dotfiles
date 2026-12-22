# Command routing

## Command routing

| Task | Read |
| --- | --- |
| Scaffold or update skills (`init`, `capture`, `skills`) | [init-and-scaffold.md](init-and-scaffold.md) |
| Install registry items (`add`, `catalog`) | Use the `hyperframes-registry` skill |
| Verify correctness (`lint`, `check`, compatibility `validate` / `inspect` / `layout`, `snapshot`, `keyframes`, `beats`) | [lint-validate-inspect.md](lint-validate-inspect.md) |
| Preview, present, render, or publish (`preview`, `play`, `present`, `render`, `publish`, `feedback`) | [preview-render.md](preview-render.md) |
| Compare candidate frames or grades (`compare`, `grade-compare`) | [lint-validate-inspect.md](lint-validate-inspect.md) |
| Diagnose the environment (`doctor`, `browser`) | [doctor-browser.md](doctor-browser.md) |
| Choose or run hosted/distributed rendering (`cloud`, `lambda`, `cloudrun`) | [cloud-rendering.md](cloud-rendering.md) |
| Operate AWS Lambda in detail (`lambda deploy`, `sites`, `render`, `progress`, `destroy`, `policies`) | [lambda.md](lambda.md) |
| Use project/account/tooling commands (`info`, `upgrade`, `compositions`, `docs`, `benchmark`, `auth`, `telemetry`) | [upgrade-info-misc.md](upgrade-info-misc.md) |
| Preprocess assets (`tts`, `transcribe`, `remove-background`) | Use the `media-use` skill; see [upgrade-info-misc.md](upgrade-info-misc.md) for CLI entry points |

Run `npx hyperframes <command> --help` before using uncommon or release-sensitive flags.
