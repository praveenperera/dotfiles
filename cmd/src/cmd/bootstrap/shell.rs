//! Installs the managed shell startup files without replacing existing ones

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use colored::Colorize;
use eyre::{Result, WrapErr};

const MANAGED_DIR: &str = "managed-shell";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartupFile {
    Bashrc,
    Zshenv,
    Zshrc,
}

impl StartupFile {
    const ALL: [Self; 3] = [Self::Bashrc, Self::Zshenv, Self::Zshrc];

    fn name(self) -> &'static str {
        match self {
            Self::Bashrc => "bashrc",
            Self::Zshenv => "zshenv",
            Self::Zshrc => "zshrc",
        }
    }

    fn target(self, home: &Path) -> PathBuf {
        home.join(format!(".{}", self.name()))
    }
}

/// Startup files that one shell reads together. `zshrc` relies on state that the
/// managed `zshenv` sets, so a shell never gets managed files next to others
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ShellKind {
    Bash,
    Zsh,
}

impl ShellKind {
    const ALL: [Self; 2] = [Self::Bash, Self::Zsh];

    fn files(self) -> &'static [StartupFile] {
        match self {
            Self::Bash => &[StartupFile::Bashrc],
            Self::Zsh => &[StartupFile::Zshenv, StartupFile::Zshrc],
        }
    }
}

/// A checkout whose managed startup files are all present and readable
struct ManagedSources {
    dir: PathBuf,
}

impl ManagedSources {
    /// Returns the unusable source paths when the checkout is older or partial
    fn load(dotfiles_dir: &Path) -> std::result::Result<Self, Vec<PathBuf>> {
        let dir = dotfiles_dir.join(MANAGED_DIR);
        let unusable = StartupFile::ALL
            .iter()
            .map(|file| dir.join(file.name()))
            .filter(|source| {
                !fs::read_to_string(source).is_ok_and(|contents| !contents.trim().is_empty())
            })
            .collect::<Vec<_>>();

        if unusable.is_empty() {
            Ok(Self { dir })
        } else {
            Err(unusable)
        }
    }

    fn source(&self, file: StartupFile) -> PathBuf {
        self.dir.join(file.name())
    }

    fn target_state(&self, file: StartupFile, home: &Path) -> Result<TargetState> {
        let target = file.target(home);
        let metadata = match fs::symlink_metadata(&target) {
            Ok(metadata) => metadata,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(TargetState::Absent),
            Err(err) => {
                return Err(err).wrap_err_with(|| format!("could not inspect {}", target.display()))
            }
        };

        let source = fs::canonicalize(self.source(file))?;
        let is_managed = metadata.is_symlink()
            && fs::canonicalize(&target).is_ok_and(|resolved| resolved == source);

        Ok(if is_managed {
            TargetState::Managed
        } else {
            TargetState::Unmanaged
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TargetState {
    Absent,
    Managed,
    /// Any other file, directory or link, including a dangling link
    Unmanaged,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum ShellSync {
    Checked {
        linked: Vec<PathBuf>,
        preserved: Vec<PathBuf>,
    },
    /// The checkout lacks these sources, so the home was left alone
    IncompleteSources(Vec<PathBuf>),
}

impl ShellSync {
    pub(super) fn report(&self) {
        match self {
            Self::Checked { linked, preserved } => {
                for target in linked {
                    println!(
                        "{} {}",
                        "linked shell file".green(),
                        target.display().to_string().blue()
                    );
                }
                for target in preserved {
                    println!(
                        "{} {}",
                        "kept existing shell file, see docs/shell-setup.md to switch:".yellow(),
                        target.display().to_string().blue()
                    );
                }
            }
            Self::IncompleteSources(sources) => {
                for source in sources {
                    println!(
                        "{} {}",
                        "left shell files unchanged, update the dotfiles checkout. Missing or unusable:"
                            .yellow(),
                        source.display().to_string().blue()
                    );
                }
            }
        }
    }
}

/// Links a shell's managed files only when none of its existing files are unmanaged.
/// Switching an existing setup is an explicit step described in `docs/shell-setup.md`
pub(super) fn sync(home: &Path, dotfiles_dir: &Path) -> Result<ShellSync> {
    let sources = match ManagedSources::load(dotfiles_dir) {
        Ok(sources) => sources,
        Err(unusable) => return Ok(ShellSync::IncompleteSources(unusable)),
    };

    let mut linked = Vec::new();
    let mut preserved = Vec::new();

    for shell in ShellKind::ALL {
        let mut absent = Vec::new();
        let mut unmanaged = Vec::new();

        for &file in shell.files() {
            match sources.target_state(file, home)? {
                TargetState::Absent => absent.push(file),
                TargetState::Managed => {}
                TargetState::Unmanaged => unmanaged.push(file.target(home)),
            }
        }

        if !unmanaged.is_empty() {
            preserved.extend(unmanaged);
            continue;
        }

        for file in absent {
            let target = file.target(home);
            symlink(sources.source(file), &target)
                .wrap_err_with(|| format!("could not link {}", target.display()))?;
            linked.push(target);
        }
    }

    Ok(ShellSync::Checked { linked, preserved })
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::path::{Path, PathBuf};

    use tempfile::{tempdir, TempDir};

    use super::{sync, ShellSync};

    const FILES: [&str; 3] = ["bashrc", "zshenv", "zshrc"];

    struct Fixture {
        _dir: TempDir,
        home: PathBuf,
        dotfiles: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let dir = tempdir().unwrap();
            let home = dir.path().join("home");
            let dotfiles = home.join("code/dotfiles");
            fs::create_dir_all(dotfiles.join("managed-shell")).unwrap();
            for file in FILES {
                fs::write(dotfiles.join(file), format!("root {file}\n")).unwrap();
                fs::write(
                    dotfiles.join("managed-shell").join(file),
                    format!("managed {file}\n"),
                )
                .unwrap();
            }

            Self {
                _dir: dir,
                home,
                dotfiles,
            }
        }

        fn target(&self, file: &str) -> PathBuf {
            self.home.join(format!(".{file}"))
        }

        fn managed(&self, file: &str) -> PathBuf {
            self.dotfiles.join("managed-shell").join(file)
        }

        fn sync(&self) -> ShellSync {
            sync(&self.home, &self.dotfiles).unwrap()
        }
    }

    fn checked(linked: &[PathBuf], preserved: &[PathBuf]) -> ShellSync {
        ShellSync::Checked {
            linked: linked.to_vec(),
            preserved: preserved.to_vec(),
        }
    }

    fn is_absent(path: &Path) -> bool {
        fs::symlink_metadata(path).is_err()
    }

    #[test]
    fn fresh_home_gets_every_managed_link_and_repeat_runs_change_nothing() {
        let fixture = Fixture::new();
        let targets = FILES.map(|file| fixture.target(file));

        assert_eq!(fixture.sync(), checked(&targets, &[]));
        assert_eq!(fixture.sync(), checked(&[], &[]));
        for file in FILES {
            assert_eq!(
                fs::read_link(fixture.target(file)).unwrap(),
                fixture.managed(file)
            );
        }
    }

    #[test]
    fn existing_links_to_the_checkout_root_are_kept() {
        let fixture = Fixture::new();
        for file in FILES {
            symlink(fixture.dotfiles.join(file), fixture.target(file)).unwrap();
        }

        let targets = FILES.map(|file| fixture.target(file));
        assert_eq!(fixture.sync(), checked(&[], &targets));
        for file in FILES {
            assert_eq!(
                fs::read_link(fixture.target(file)).unwrap(),
                fixture.dotfiles.join(file)
            );
        }
    }

    #[test]
    fn stock_bashrc_is_kept_while_an_unconfigured_zsh_is_linked() {
        let fixture = Fixture::new();
        fs::write(fixture.target("bashrc"), "stock\n").unwrap();

        assert_eq!(
            fixture.sync(),
            checked(
                &[fixture.target("zshenv"), fixture.target("zshrc")],
                &[fixture.target("bashrc")]
            )
        );
        assert_eq!(
            fs::read_to_string(fixture.target("bashrc")).unwrap(),
            "stock\n"
        );
    }

    #[test]
    fn one_unmanaged_zsh_file_keeps_managed_zsh_files_out() {
        let fixture = Fixture::new();
        let missing = fixture.home.join("missing-zshrc");
        symlink(&missing, fixture.target("zshrc")).unwrap();

        assert_eq!(
            fixture.sync(),
            checked(&[fixture.target("bashrc")], &[fixture.target("zshrc")])
        );
        assert_eq!(fs::read_link(fixture.target("zshrc")).unwrap(), missing);
        assert!(is_absent(&fixture.target("zshenv")));
    }

    #[test]
    fn interrupted_install_is_completed() {
        let fixture = Fixture::new();
        symlink(fixture.managed("zshenv"), fixture.target("zshenv")).unwrap();

        assert_eq!(
            fixture.sync(),
            checked(&[fixture.target("bashrc"), fixture.target("zshrc")], &[])
        );
    }

    #[test]
    fn older_checkout_changes_neither_fresh_nor_existing_homes() {
        let fixture = Fixture::new();
        fs::remove_dir_all(fixture.dotfiles.join("managed-shell")).unwrap();
        let sources = FILES.map(|file| fixture.managed(file)).to_vec();

        assert_eq!(
            fixture.sync(),
            ShellSync::IncompleteSources(sources.clone())
        );
        for file in FILES {
            assert!(is_absent(&fixture.target(file)));
        }

        // a link already switched to managed-shell/ also survives an older checkout
        symlink(fixture.dotfiles.join("bashrc"), fixture.target("bashrc")).unwrap();
        symlink(fixture.managed("zshenv"), fixture.target("zshenv")).unwrap();
        fs::write(fixture.target("zshrc"), "local\n").unwrap();

        assert_eq!(fixture.sync(), ShellSync::IncompleteSources(sources));
        assert_eq!(
            fs::read_link(fixture.target("bashrc")).unwrap(),
            fixture.dotfiles.join("bashrc")
        );
        assert_eq!(
            fs::read_link(fixture.target("zshenv")).unwrap(),
            fixture.managed("zshenv")
        );
        assert_eq!(
            fs::read_to_string(fixture.target("zshrc")).unwrap(),
            "local\n"
        );
    }

    #[test]
    fn any_unusable_source_blocks_the_whole_install() {
        type Damage = fn(&Path);
        let damages: [Damage; 4] = [
            |source| fs::remove_file(source).unwrap(),
            |source| fs::write(source, "\n").unwrap(),
            |source| {
                fs::remove_file(source).unwrap();
                fs::create_dir(source).unwrap();
            },
            |source| {
                fs::remove_file(source).unwrap();
                symlink("missing", source).unwrap();
            },
        ];

        for damage in damages {
            for damaged in FILES {
                let fixture = Fixture::new();
                damage(&fixture.managed(damaged));

                assert_eq!(
                    fixture.sync(),
                    ShellSync::IncompleteSources(vec![fixture.managed(damaged)])
                );
                for file in FILES {
                    assert!(is_absent(&fixture.target(file)));
                }
            }
        }
    }
}
