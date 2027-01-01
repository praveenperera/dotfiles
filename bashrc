# shellcheck shell=bash disable=SC1091
# sshd can start noninteractive Bash through this file
if [[ $OSTYPE == linux* && -f $HOME/.config/hostctl/environment.sh && -r $HOME/.config/hostctl/environment.sh ]]; then
  . "$HOME/.config/hostctl/environment.sh"
else
  if [[ -r $HOME/.cargo/env ]]; then . "$HOME/.cargo/env"; fi

  # empty entries make Bash search the current directory
  while [[ $PATH == *::* ]]; do PATH=${PATH//::/:}; done
  PATH=${PATH#:}
  PATH=${PATH%:}

  # avoid duplicate entries in nested shells and provider snapshots
  if [[ -d $HOME/.local/go/bin && :$PATH: != *":$HOME/.local/go/bin:"* ]]; then
    PATH="${PATH:+$PATH:}$HOME/.local/go/bin"
  fi
  if [[ :$PATH: != *":$HOME/go/bin:"* ]]; then PATH="$HOME/go/bin${PATH:+:$PATH}"; fi
  if [[ :$PATH: != *":$HOME/.local/bin:"* ]]; then PATH="$HOME/.local/bin${PATH:+:$PATH}"; fi
  if [[ :$PATH: != *":$HOME/.grok/bin:"* ]]; then PATH="$HOME/.grok/bin${PATH:+:$PATH}"; fi
  export PATH

  if [[ $OSTYPE == linux* && -d /build/tmp && ${TMPDIR:-/tmp} == /tmp ]]; then
    export TMPDIR=/build/tmp
  fi
fi

# live adapters stay in private-workbench
export GPU_AB_ADAPTERS="$HOME/code/private-workbench/ops/{name}/hill-climb/gpu-ab.toml"

[[ $- == *i* ]] || return 0

alias python=python3
alias pip=pip3
alias sht='"$HOME/.t3/worktrees/cloud-project-system/praveen-rust-test-coverage/utils/showtime/sht"'
alias showtime='"$HOME/.t3/worktrees/cloud-project-system/praveen-rust-test-coverage/utils/showtime/sht"'

if [[ -r $HOME/.grok/completions/bash/grok.bash ]]; then . "$HOME/.grok/completions/bash/grok.bash"; fi
if [[ -r $HOME/.grok/completions/bash/gork.bash ]]; then . "$HOME/.grok/completions/bash/gork.bash"; fi
