# Claude Code's Bash tool runs bash (`CLAUDE_CODE_SHELL` in claude/settings.json) and
# snapshots this file at startup; interactive shells stay on zsh
. "$HOME/.cargo/env"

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
