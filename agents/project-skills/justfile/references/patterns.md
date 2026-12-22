# Structure and common patterns

## Recommended Structure

Organize with groups and sections:

```just
[default]
list:
    @just --list

# ------------------------------------------------------------------------------
# build
# ------------------------------------------------------------------------------

[group('build')]
build:
    cargo build

[group('build')]
build-release:
    cargo build --release

[private]
alias br := build-release

# ------------------------------------------------------------------------------
# test
# ------------------------------------------------------------------------------

[group('test')]
test *args="":
    cargo test {{args}}

[group('test')]
[working-directory: 'tests']
integration:
    ./run-integration.sh
```

## Common Patterns

### Default recipe lists available commands
```just
[default]
list:
    @just --list
```

### CI recipe chains multiple checks
```just
[group('ci')]
[script('bash')]
ci:
    set -e
    just fmt --check
    just lint
    just test
```

### Confirmation for dangerous operations
```just
[confirm("Delete all build artifacts?")]
[group('util')]
clean:
    rm -rf target/ build/ dist/
```

### Cross-platform recipes
```just
[linux]
open path:
    xdg-open {{path}}

[macos]
open path:
    open {{path}}

[windows]
open path:
    start {{path}}
```

### Notification helpers
```just
[private]
notify msg:
    @say {{msg}} 2>/dev/null || echo {{msg}}
```
