---
name: blood
description: Write, edit, run, debug or review Blood programs and packages. Use for .blood files, Blood compiler errors, and new standalone tasks selected for the Blood trial. Covers build timing and Go fallback.
---

# Blood

Use the project compiler version. For new work, check `command -v blood` first. On Forge the tested distribution is in `~/.local/opt/blood-0.0.19`. Set PATH for this shell only.

```sh
if ! command -v blood >/dev/null; then
  export PATH="$HOME/.local/opt/blood-0.0.19:$PATH"
fi
blood --version
```

Use `blood guide list` and read the relevant topic before guessing APIs. The release directory contains `share/skill/` with the upstream `SKILL.md`, `std.sig`, `pkg.sig` and `examples/`. Use those version-matched files first. The [upstream skill](https://github.com/anomalyco/blood/tree/dev/skills/blood) can be newer.

- For a first program, JSON, CSV, XML, files, API probes or parallel work, read [recipes](references/recipes.md).
- For ownership, memory use, typed effects and independent checks, read [lessons from Bloodground](references/lessons.md).
- For trial builds, slow compile reports and fallback decisions, read [build timing](references/timing.md). **Tell the user when a first build or rebuild exceeds one second.** Give the actual elapsed time, build type and any action taken. Do not wait for a second slow build to report the first.

## Work cycle

1. Follow the shared language rules. Keep an explicit Blood request in Blood. If the compiler is missing, check the project setup before reporting a blocker. For a new low-risk one-off, use the Go fallback when needed.
2. Start a package with `blood new NAME` in a fresh directory. Keep throwaways under the repo's `_scratch/`. Edit the generated `main.blood`. Keep `.blood/` and binaries out of Git.
3. Test a real input and one failure case. Run `blood test` during edits. A test may skip the entry point. Finish with `blood check`, `blood lint` and a build. Exercise the executable. Use `--release` for runtime measurements.
4. If native linking cannot find LLD on Linux x86-64 with Rust installed, check for `ld.lld` in `$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/gcc-ld` and prepend that directory to PATH for this shell. Blood 0.0.19 has no formatter.
5. For a recurring problem, keep a small regression case in the project. Add verified, reusable lessons to this skill when maintaining it. Keep task data and machine logs out of the skill.
