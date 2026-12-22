# Syntax

## Quick Reference

```just
# Recipe with doc comment
recipe-name:
    echo "commands are indented with 4 spaces or 1 tab"

# Recipe with parameters
greet name="world":
    echo "Hello, {{name}}!"

# Recipe with dependencies
build: clean compile
    echo "Built!"

# Shebang recipe for multi-line scripts
test:
    #!/usr/bin/env bash
    set -euxo pipefail
    cargo test
```

## Core Syntax

### Recipes

```just
# Basic recipe
build:
    cargo build

# With parameters (with defaults)
test target="all" flags="":
    cargo test {{target}} {{flags}}

# Variadic: + = one or more, * = zero or more
backup +FILES:
    cp {{FILES}} /backup/

deploy *FLAGS:
    ./deploy.sh {{FLAGS}}

# Dependencies run before recipe
test: build
    ./test

# Sequential dependencies with &&
release: build && deploy notify
```

### Variables

```just
version := "1.0.0"
build_dir := "target"

# Backtick captures command output
git_hash := `git rev-parse --short HEAD`

# Environment variable access
home := env('HOME')
editor := env('EDITOR', 'vim')  # with default
```

### Settings

```just
set shell := ["bash", "-uc"]
set dotenv-load                    # load .env file
set positional-arguments           # pass args as $1, $2
set export                         # export all vars as env vars
set working-directory := "subdir"  # change working dir
set quiet                          # suppress command echo
```

### Attributes

```just
[group('build')]                   # group in --list output
[private]                          # hide from --list
[no-cd]                            # don't change directory
[confirm("Delete all?")]           # require confirmation
[working-directory: 'subdir']      # per-recipe working dir
[script('bash')]                   # run as bash script
[linux]                            # only run on Linux
[macos]                            # only run on macOS
[windows]                          # only run on Windows
[unix]                             # run on any Unix
[default]                          # default recipe
```

### Aliases

```just
alias b := build
alias t := test

[private]
alias ba := build-android
```

### Conditionals

```just
foo := if "x" == "x" { "yes" } else { "no" }
bar := if env('CI', '') != '' { "ci" } else { "local" }

# Regex matching
baz := if "hello" =~ 'hel+o' { "match" } else { "no" }
```

### String Types

```just
single := 'no escapes: \n stays as \n'
double := "escapes work: \n is newline"
indented := '''
    lines are unindented
    based on common prefix
'''
shell_expanded := x'~/{{$USER}}'   # expands ~ and $VAR
format := f'Hello {{name}}!'       # format string
```

## Command Modifiers

```just
recipe:
    @echo "@ suppresses echo of this line"
    -failing-command  # - ignores non-zero exit
    echo "normal line is echoed then run"
```
