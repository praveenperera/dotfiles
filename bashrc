# Claude Code's Bash tool runs bash (`CLAUDE_CODE_SHELL` in claude/settings.json) and
# snapshots this file at startup; interactive shells stay on zsh
. "$HOME/.cargo/env"

# tarball Go installs live outside Homebrew; keep `go` and `go install` tools on PATH
if [ -d "$HOME/.local/go/bin" ]; then
  export PATH="$PATH:$HOME/.local/go/bin"
fi
export PATH="$HOME/go/bin:$PATH"

# zshrc defines these, and Ubuntu ships only python3 and pip3
alias python=python3
alias pip=pip3
alias sht='/home/praveen/.t3/worktrees/cloud-project-system/praveen-rust-test-coverage/utils/showtime/sht'
alias showtime='/home/praveen/.t3/worktrees/cloud-project-system/praveen-rust-test-coverage/utils/showtime/sht'

# gpu-ab looks up `--adapter <repo>` here; live adapters stay in private-workbench
export GPU_AB_ADAPTERS="$HOME/code/private-workbench/ops/{name}/hill-climb/gpu-ab.toml"

# keep temp files off RAM-backed /tmp tmpfs on Linux build hosts
if [ -d /build/tmp ] && [ "${TMPDIR:-/tmp}" = "/tmp" ]; then
  export TMPDIR="/build/tmp"
fi


# Added by Antigravity CLI installer
export PATH="/Users/praveen/.local/bin:$PATH"




# >>> grok installer >>>
export PATH="$HOME/.grok/bin:$PATH"
[[ -r "$HOME/.grok/completions/bash/grok.bash" ]] && source "$HOME/.grok/completions/bash/grok.bash"
if [[ -r "$HOME/.grok/completions/bash/gork.bash" ]]; then source "$HOME/.grok/completions/bash/gork.bash"; fi
# <<< grok installer <<<
