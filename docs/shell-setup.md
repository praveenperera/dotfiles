# Shell setup

The managed startup files live in `managed-shell/`. A home without
startup files gets these links from `hostctl shell-links` on managed
Linux, or from `cmd config` and `cmd bootstrap`.

| Home link | File in the checkout | When it runs |
| --- | --- | --- |
| `~/.bashrc` | `managed-shell/bashrc` | Interactive Bash, the Ubuntu profile and Bash remote commands from SSH |
| `~/.zshenv` | `managed-shell/zshenv` | Zsh commands, logins and interactive sessions with startup files enabled |
| `~/.zshrc` | `managed-shell/zshrc` | Interactive Zsh |

## Check `cmd` before running it

Commit `4b93ba33` made `cmd config` and `cmd bootstrap` keep existing
startup files. This guide describes a `cmd` binary built with that
commit, used with a checkout that also contains it.

**Older binaries replace your startup files without a backup.** Release
`v0.0.358` overwrites the ignored root `zshrc`, deletes `~/.bashrc`,
`~/.zshenv` and `~/.zshrc`, then links them to the root files. It also
replaces links to `managed-shell/`. Updating the checkout does not update
the installed binary. `cmd --version` cannot confirm the change, because
source builds from before and after it can both report `0.0.358`.

Before running either command, check the installed binary and the checkout:

```sh
grep -aq 'kept existing shell file' "$(command -v cmd)" &&
  git -C ~/code/dotfiles merge-base --is-ancestor 4b93ba33 HEAD &&
  echo "cmd keeps existing shell files"
```

If it does not print that line, do not run `cmd config` or
`cmd bootstrap`. Update the checkout first. Then, with Rust installed,
build and install `cmd` from it and repeat the check:

```sh
cd ~/code/dotfiles/cmd
./release
```

This step leaves the startup files alone. Without Rust, wait for a
release that contains the commit. After `git fetch --tags`,
`git tag --contains 4b93ba33` lists the suitable release tags.

`cmd update`, `cmd/release-minimal` and `cmd release` without Rust install
the latest published release, which can be older than the checkout.
`./bootstrap minimal` does the same, then runs `cmd bootstrap` at once.
Do not use it on a home with startup files to keep until the latest
release contains the commit.

## What `cmd` keeps

With a binary and checkout that pass the check, existing startup files
and links stay in place, including links to the root `bashrc`, `zshenv`
and ignored `zshrc`. Updating the checkout and rerunning `cmd config` or
`cmd bootstrap` never switch them. `cmd` checks Bash and Zsh separately
and prints each file it keeps. It links a missing file only when that
shell has no other startup file in the table. To switch Zsh with
`cmd config`, move both `~/.zshenv` and `~/.zshrc`.

`cmd` needs all three managed files in `~/code/dotfiles`. With an older
or partial checkout it leaves every shell file alone and prints the
missing sources. Update the checkout, then rerun `cmd config`.

## Switch existing files

Hostctl preserves old links too. `hostctl shell-links` reports
`preserved ..., merge manually` and exits with an error until you move
them. On managed Linux, follow
[the hostctl steps](https://github.com/praveenperera/homelab/blob/master/hostctl/docs/provisioning.md#switch-existing-shell-links).
They use the same backup as below.

1. Keep a working session open. Check that all three managed files exist.
   Inspect `~/.bashrc`, `~/.zshenv` and `~/.zshrc` with `ls -l` and
   `readlink`. Move local customizations out of the old files first.
2. Create a private backup directory outside the checkout and record its
   path. Move only confirmed links to the old root files into it, for
   example:

   ```sh
   backup=$(mktemp -d "$HOME/shell-links.XXXXXXXX")
   mv -n "$HOME/.zshrc" "$backup/"
   ```

   Repeat for each confirmed old link. Resolve unrelated files and links
   manually.
3. On managed Linux, run `hostctl shell-links`, then
   `hostctl shell-links --check`. On other hosts,
   [check `cmd`](#check-cmd-before-running-it), then run `cmd config`.
   Confirm with `readlink` that the links point to `managed-shell/`. Keep
   the backup until new logins pass.

On a new Ubuntu home, a `cmd` that passes the check keeps the stock
`~/.bashrc`. `hostctl shell-links` saves that file as
`~/.bashrc.hostctl-backup` and links the managed one.

## Managed Linux

Use `hostctl shell-links` for these links. Full dotfiles bootstrap also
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

To recover, move aside only links that still point to `managed-shell/`.
Then restore the saved links, login file and environment together, for
example with `mv -n "$backup/.zshrc" "$HOME/.zshrc"`. Start new shells
and check the tool paths again.

## Other hosts

Without a readable Linux fragment, the shells use local tools and load
the Cargo setup file if present. They remove empty search path entries
after this step. macOS ignores the fragment. Homebrew,
Apple SDK paths and Mac-specific shell helpers use the macOS branch.

## Editing and testing

Edit [the template](../cmd/templates/zshrc.j2) and run
`cargo run --manifest-path cmd/Cargo.toml --example zshrc` from the root
of an isolated checkout. Commit the regenerated
[managed-shell/zshrc](../managed-shell/zshrc) with the template.
New links point to the checked-in file directly. The generator leaves the
ignored root `zshrc` alone.

Run these checks from the repository root. The shell test needs an
unprivileged Linux account with Bash, Zsh and util-linux `script`.
It uses temporary homes and synthetic tools. It does not run bootstrap.

```sh
bash cmd/tests/shell-startup.sh
cd cmd
cargo test --example zshrc
cargo test --bin cmd cmd::bootstrap::
```
