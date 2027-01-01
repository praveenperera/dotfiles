. "$HOME/.cargo/env"

# keep Homebrew tools available to non-login shells such as remote SSH commands
export PATH="/opt/homebrew/bin:/opt/homebrew/sbin:$PATH"

# a tmux server started from a non-interactive shell inherits only this PATH, and
# its run-shell bindings call `cmd` from here
export PATH="$PATH:$HOME/.local/bin"

# tarball Go installs live outside Homebrew; mason's Go tools need `go` on PATH
if [ -d "$HOME/.local/go/bin" ]; then
  export PATH="$PATH:$HOME/.local/go/bin"
fi

# gpu-ab looks up `--adapter <repo>` here; live adapters stay in private-workbench
export GPU_AB_ADAPTERS="$HOME/code/private-workbench/ops/{name}/hill-climb/gpu-ab.toml"

# keep temp files off RAM-backed /tmp tmpfs on Linux build hosts
if [ -d /build/tmp ] && [ "${TMPDIR:-/tmp}" = "/tmp" ]; then
  export TMPDIR="/build/tmp"
fi
