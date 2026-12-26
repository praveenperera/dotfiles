# this file also runs for remote commands and noninteractive shells
typeset -U path
if [[ $OSTYPE == linux* && -f $HOME/.config/hostctl/environment.sh && -r $HOME/.config/hostctl/environment.sh ]]; then
  # use POSIX field splitting inside the shared fragment only
  emulate sh -c '. "$HOME/.config/hostctl/environment.sh"'
  typeset -g _dotfiles_hostctl=1
else
  unset _dotfiles_hostctl
  if [[ -r $HOME/.cargo/env ]]; then . "$HOME/.cargo/env"; fi
  path=("${(@)path:#}")
  if [[ $OSTYPE == darwin* ]]; then
    path=(/opt/homebrew/bin /opt/homebrew/sbin "${path[@]}")
  fi

  # a tmux server started over SSH needs cmd on its inherited path
  path+=("$HOME/.local/bin")
  if [[ -d $HOME/.local/go/bin ]]; then path+=("$HOME/.local/go/bin"); fi
  if [[ $OSTYPE == linux* && -d /build/tmp && ${TMPDIR:-/tmp} == /tmp ]]; then
    export TMPDIR=/build/tmp
  fi
fi

# live adapters stay in private-workbench
export GPU_AB_ADAPTERS="$HOME/code/private-workbench/ops/{name}/hill-climb/gpu-ab.toml"
