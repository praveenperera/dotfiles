fmt:
    cd cmd && cargo fmt

clippy:
    cd cmd && cargo clippy

check:
    cd cmd && cargo check

bacon:
    cd cmd && bacon

update:
    cd cmd && cargo update

nvim-check:
    ./nvim/scripts/check

# Check client settings and validate all shared skills (pure Rust, no Python subprocesses)
skills-check: skill-size
    cd cmd && cargo run --quiet --example check_skills

# Run deterministic hook, config, and split eval harness (train + held-out validation)
skills-eval *args="": skills-check
    mkdir -p cmd/secrets
    cd cmd && cargo build --quiet --bin cmd && cargo run --quiet --example eval_skills -- {{args}}

# Keep the entry small even when a skill includes a large manual
skill-size:
    #!/usr/bin/env bash
    set -euo pipefail
    failed=0
    for entry in agents/{skills,project-skills}/*/SKILL.md; do
        [[ -f "$entry" && ! -L "${entry%/*}" && ! -L "$entry" ]] || continue
        words=$(wc -w < "$entry")
        if (( words > 375 )); then
            echo "$entry has $words words (limit 375). Move details into task-specific guides." >&2
            failed=1
        elif (( words > 220 )); then
            found=0
            while IFS= read -r guide; do
                if [[ -f "${entry%/*}/$guide" && ! "${entry%/*}/$guide" -ef "$entry" ]]; then
                    found=1
                    break
                fi
            done < <(grep -Eo '\]\([.a-zA-Z0-9_/-]+\.md(#[^)]*)?\)' "$entry" | cut -c3- | cut -d "#" -f1 | cut -d ")" -f1)
            if (( ! found )); then
                echo "$entry has $words words. Above 220 words, link a local Markdown guide or shorten the entry." >&2
                failed=1
            fi
        fi
    done
    exit "$failed"
