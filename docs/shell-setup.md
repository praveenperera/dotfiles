# Shell setup

A fresh checkout includes all three startup files. The full dotfiles setup
and the hostctl shell setup use the same links.

| Home link | File in the checkout | When it runs |
| --- | --- | --- |
| `~/.bashrc` | `bashrc` | Interactive Bash, the Ubuntu profile and Bash remote commands from SSH |
| `~/.zshenv` | `zshenv` | Zsh commands, logins and interactive sessions with startup files enabled |
| `~/.zshrc` | `zshrc` | Interactive Zsh |

## Managed Linux

Use the hostctl shell setup for these links. Full dotfiles bootstrap also
installs tools and updates unrelated settings. It is unnecessary for SSH.

Hostctl supplies `~/.config/hostctl/environment.sh`. Bash and Zsh read
this quiet POSIX file before interactive setup. Zsh uses POSIX rules
only while it reads the fragment. The fragment sets the tool order and
temporary directories. Put explicit project overrides after startup.
Aliases such as `sht` and `showtime`, completion scripts, Zsh plugins and
`~/.secrets.zsh` are interactive only.

Hostctl owns Bash login repair. The normal Ubuntu profile reads
`~/.bashrc`, then can add `~/bin` and `~/.local/bin` ahead of managed
tools. The login file must load the environment again after the profile.
Keep a backup of the old login file. Merge unfamiliar login settings
manually.

A bare `bash -c` or Bash heredoc inherits the parent environment. A
managed launcher can pass the fragment as `BASH_ENV` for an otherwise
empty environment. Keep an explicit hook and do not set this variable
globally. For a check, compare `command -v go` and `command -v node`
in a new terminal, in `bash -lc` and over SSH from a neutral directory.
An SSH command that runs `true` should produce no shell output.

To recover, restore the previous links, login file and environment
together. Start new shells and check the tool paths again.

## Other hosts

Without a readable Linux fragment, the shells use local tools and load
the Cargo setup file if present. They remove empty search path entries
after this step. macOS ignores the fragment. Homebrew,
Apple SDK paths and Mac-specific shell helpers use the macOS branch.

## Editing and testing

Edit [the template](../cmd/templates/zshrc.j2) and run
`just generate-zshrc` in an isolated checkout. Commit the regenerated
[zshrc](../zshrc) with the template. Bootstrap links the checked-in
file directly. Before updating an older checkout, move its ignored
`zshrc` to a backup outside the checkout. Git can overwrite that file
on update. Keep the current shell open until the new file is in place.
Compare the backup and restore any local settings separately.

Run these checks from the repository root. The shell test needs an
unprivileged Linux account with Bash, Zsh and util-linux `script`.
It uses temporary homes and synthetic tools. It does not run bootstrap.

```sh
bash cmd/tests/shell-startup.sh
cd cmd
cargo test --example zshrc
cargo test --bin cmd cmd::bootstrap::link::tests
```
