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

# Check client settings and run Codex skill validation on the shared fields
skills-check:
    cd cmd && cargo run --quiet --example check_skills
