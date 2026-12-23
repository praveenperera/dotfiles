# Build timing during the trial

For backend comparisons, verify that the requested backend produced the executable. On Linux x86-64 with Blood 0.0.19, use `BLOOD_DEV_BACKEND=x64 BLOOD_DEV_STRICT=1 BLOOD_DEV_STATS=dev.stats blood build --dev` to prevent silent LLVM fallback. BloodCAD hit an unsupported CRC32 operation. Record a rejected build as unsupported and keep the default backend for normal work.

Time actual builds. Run `time blood build --dev -o NAME` and execute the binary separately. Use `time go build -o NAME .` for a comparable Go package. Record elapsed wall time. Keep the existing cache. The first build of a task may already have cached dependencies. Exclude setup, tests and execution. Do not infer compile time from `blood run`.

Record the first successful development build and the next rebuild after a real edit. Keep timing subsequent edits if the rebuild was slow. Never add dummy edits or rewrite a working tool to get a measurement.

- **Any first build or rebuild over 1 s:** tell the user in the next update or final answer. For example, “Blood took 2.3 s to build and 0.4 s after an edit. I kept Blood.” Label release timings separately.
- **Two edited builds over 1 s each:** compare a similar Go build on this host if available. Use Go for the one-off if faster. If no comparison exists, say so. A slow first build alone does not establish slow iteration.
- **Blocked one-off:** use Go if Blood is missing, lacks the required library or still fails after one focused fix. Give the reason. Respect an explicit language choice. Use Rust for maintained work that cannot meet the research checks.

Append one row per tool and compiler to `~/.local/state/blood-trial/builds.tsv`. The seven columns are Central date, host, task category, compiler and version, first seconds, edit seconds and fallback reason. Use `-` for missing values. Keep categories and reasons short. Omit input data, arguments, private paths and secrets. Replace the sample values with observations.

```sh
mkdir -p "$HOME/.local/state/blood-trial"
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
  "$(TZ=America/Chicago date +%F)" "$(hostname -s)" json-cli 'blood 0.0.19' 0.43 0.17 - \
  >> "$HOME/.local/state/blood-trial/builds.tsv"
```
