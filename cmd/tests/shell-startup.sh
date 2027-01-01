#!/bin/bash
# Linux startup integration with a synthetic hostctl fragment
# child shells must expand all fixture variables themselves
# shellcheck disable=SC2016
set -euo pipefail
if (( EUID == 0 )); then echo "Run as an unprivileged user" >&2; exit 1; fi
repo=$(cd "$(dirname "$0")/../.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
home="$scratch/test user"
mkdir -p "$home"/{.config/hostctl,.local/bin,.local/go/bin,.cargo,.grok/completions/bash,tools,project/bin,neutral}
for file in bashrc zshenv zshrc; do
  ln -s "$repo/managed-shell/$file" "$home/.$file"
done
cd "$home/neutral"

# the standard profile prepends local tools after .bashrc
cat >"$home/.profile" <<'EOF'
. "$HOME/.bashrc"
export PROFILE_READ=yes PATH="$HOME/.local/bin:$PATH"
EOF
cat >"$home/.bash_profile" <<'EOF'
. "$HOME/.profile"
. "$HOME/.config/hostctl/environment.sh"
EOF
fragment="$home/.config/hostctl/environment.sh"
cat >"$fragment" <<'EOF'
export PATH="$HOME/tools:$HOME/.local/bin:/usr/bin:/bin"
export TMPDIR="${TMPDIR:-$HOME/tmp}" CLAUDE_CODE_TMPDIR="$HOME/agent-tmp"
EOF
printf 'export PATH="$HOME/project/bin:$PATH"\n' >"$home/override"
printf 'export FROM_COMPLETION="$PATH"\n' >"$home/.grok/completions/bash/grok.bash"
printf 'export FROM_PLUGIN="$PATH"\n' >"$home/.zsh_plugins.zsh"
printf 'export FROM_PRIVATE=yes\n' >"$home/.secrets.zsh"
printf 'echo unexpected-cargo-env >&2\n' >"$home/.cargo/env"

for tool in go gofmt rustc cargo uv node npm pnpm bun t3 homebased; do
  printf '#!/bin/sh\necho fixture-%s\n' "$tool" >"$home/tools/$tool"
  chmod +x "$home/tools/$tool"
done
for dir in .local/bin project/bin; do
  printf '#!/bin/sh\necho %s\n' "$dir" >"$home/$dir/go"
  chmod +x "$home/$dir/go"
done

# compare exact output including trailing whitespace and stderr from startup
check() {
  local label=$1
  shift
  printf ok >"$scratch/expected"
  if ! env -i HOME="$home" PATH=/usr/bin:/bin TERM=xterm LC_ALL=C "$@" \
    >"$scratch/out" 2>"$scratch/err" || [[ -s $scratch/err ]] || ! cmp -s "$scratch/expected" "$scratch/out"; then
    printf 'FAIL %s\n' "$label" >&2
    cat "$scratch/out" "$scratch/err" >&2
    exit 1
  fi
  printf 'ok %s\n' "$label"
}

cat >"$home/check" <<'EOF'
set -e
[[ $PATH == "$HOME/tools:$HOME/.local/bin:/usr/bin:/bin" ]]
[[ $TMPDIR == "$HOME/tmp" && $CLAUDE_CODE_TMPDIR == "$HOME/agent-tmp" ]]
[[ $PWD == "$HOME/neutral" ]]
for tool in go gofmt rustc cargo uv node npm pnpm bun t3 homebased; do
  [[ $(command -v "$tool") == "$HOME/tools/$tool" ]]
  [[ $("$tool" --version) == "fixture-$tool" ]]
done
if [[ $- == *i* ]]; then
  alias sht >/dev/null
  alias showtime >/dev/null
  if [[ -n $ZSH_VERSION ]]; then
    [[ $FROM_PLUGIN == "$PATH" && $FROM_PRIVATE == yes ]]
  else
    [[ $FROM_COMPLETION == "$PATH" ]]
  fi
else
  if alias sht >/dev/null 2>&1 || alias showtime >/dev/null 2>&1; then exit 1; fi
  [[ -z $FROM_PRIVATE$FROM_PLUGIN$FROM_COMPLETION ]]
fi
printf ok
EOF
check bash-login bash -lc '[[ $PROFILE_READ == yes ]] && . "$HOME/check"'
check bash-command BASH_ENV="$fragment" bash -c '. "$HOME/check"'
check bash-heredoc BASH_ENV="$fragment" bash <<'EOF'
. "$HOME/check"
EOF
check bash-repeat bash -c 'set -eu; . ~/.bashrc; . ~/.bashrc; set +u; . "$HOME/check"'
check zsh-command zsh -c '. "$HOME/check"'
check zsh-login zsh -lc '. "$HOME/check"'
check zsh-repeat zsh -c 'set -eu; . ~/.zshenv; . ~/.zshrc; set +u; . "$HOME/check"'
for shell in bash zsh; do
  check "$shell-interactive" script -qec "$shell -ic '. ~/.${shell}rc; . ~/check'" /dev/null </dev/null
  check "$shell-interactive-login" script -qec "$shell -lic '. ~/check'" /dev/null </dev/null
done

check no-startup bash --noprofile --norc -c '[[ -z $TMPDIR && $PATH == /usr/bin:/bin ]] && printf ok'
check no-zshenv zsh -fc '[[ -z $TMPDIR && $PATH != *"$HOME/tools"* ]] && printf ok'
check explicit-hook BASH_ENV="$home/override" bash -c '[[ $(go) == project/bin && -z $TMPDIR ]] && printf ok'
for shell in bash zsh; do
  check "$shell-override" TMPDIR="$home/custom" "$shell" -lc \
    '[[ $(command -v go) == "$HOME/tools/go" ]] && cd ~/project && . ~/override && [[ $TMPDIR == "$HOME/custom" && $(go) == project/bin && -z $BASH_ENV ]] && printf ok'
done

# simulate platform selection only, without a Mac or any Apple commands
rm "$home/.cargo/env"
check darwin-bash bash -c 'OSTYPE=darwin; . ~/.bashrc; [[ -z $TMPDIR && $PATH != *"$HOME/tools"* ]] && printf ok'
check darwin-zsh zsh -fic 'OSTYPE=darwin; . ~/.zshenv; . ~/.zshrc
  [[ -z $TMPDIR && $PATH == *"/opt/homebrew/bin:"* && $PATH != *"$HOME/tools"* &&
     $ANDROID_HOME == "$HOME/Library/Android/sdk" && $PNPM_HOME == "$HOME/Library/pnpm" ]] && printf ok'
check darwin-empty-path zsh -fc 'OSTYPE=darwin; PATH=""; . ~/.zshenv
  [[ $PATH == "/opt/homebrew/bin:/opt/homebrew/sbin:$HOME/.local/bin:$HOME/.local/go/bin" ]] && printf ok'
check empty-pkg-path PKG_CONFIG_PATH= zsh -ic '[[ $PKG_CONFIG_PATH == /usr/lib/x86_64-linux-gnu/pkgconfig ]] && printf ok'

# a POSIX fragment can split PATH using IFS, including directories with spaces
cat >"$fragment" <<'EOF'
PATH=$(
  IFS=:
  set -f
  printf '%s' "$HOME/tools"
  for dir in $PATH; do
    if [ -n "$dir" ]; then printf ':%s' "$dir"; fi
  done
)
export PATH
EOF
check posix-zsh PATH="/usr/bin::$home/extra dir:" zsh -c \
  '[[ $PATH == "$HOME/tools:/usr/bin:$HOME/extra dir" && ! -o shwordsplit ]] && printf ok'

chmod 000 "$fragment"
check unreadable-bash bash -c '. ~/.bashrc; [[ $PATH == *"$HOME/.local/go/bin"* && $PATH != *"$HOME/tools"* ]] && printf ok'
check unreadable-zsh zsh -c '[[ $PATH == *"$HOME/.local/go/bin"* && $PATH != *"$HOME/tools"* ]] && printf ok'
rm -f "$fragment"
check unmanaged-bash bash -c '. ~/.bashrc; old=$PATH; . ~/.bashrc
  [[ $old == "$PATH" && $PATH == *"$HOME/.grok/bin"* && $PATH == *"$HOME/go/bin"* ]] && printf ok'
check unmanaged-zsh zsh -ic 'old=$PATH; . ~/.zshrc
  [[ $old == "$PATH" && $PATH == *"$HOME/.local/bin"* && $PATH != *homebrew* && -z $PNPM_HOME ]] && printf ok'

# rustup can append a separator even when the incoming path is empty
printf 'export PATH="$HOME/.cargo/bin:$PATH"\n' >"$home/.cargo/env"
check unmanaged-bash-empty PATH= /bin/bash -c '. ~/.bashrc
  [[ $PATH == "$HOME/.grok/bin:$HOME/.local/bin:$HOME/go/bin:$HOME/.cargo/bin:$HOME/.local/go/bin" ]] && printf ok'
check darwin-bash-empty-fields PATH=":/usr/bin:::$home/extra dir::" /bin/bash -c 'OSTYPE=darwin; . ~/.bashrc
  [[ $PATH == "$HOME/.grok/bin:$HOME/.local/bin:$HOME/go/bin:$HOME/.cargo/bin:/usr/bin:$HOME/extra dir:$HOME/.local/go/bin" ]] && printf ok'
