use std::collections::HashSet;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use askama::Template;
use colored::Colorize;
use eyre::{eyre, Result};
use toml_edit::{DocumentMut, Item, Table};
use xshell::{cmd, Shell};

use crate::{fsutil, util::has_tool, CMD_TOOLS};

use super::{
    shell, zed_extensions, ManagedDirEntry, Os, OsxDefaults, SyncSymlinkOutcome, ANTIGRAVITY_HOOKS,
    ANTIGRAVITY_RULES, CONFIG_FILE_OR_DIR, CUSTOM_CONFIG_DIR_ENTRIES, CUSTOM_CONFIG_OR_DIR,
    DOTFILES, MAC_ONLY_CUSTOM_CONFIG_OR_DIR, T3_ANTIGRAVITY_PROVIDERS_DIR,
};

const DOTFILES_GIT_TOOLS_EXTENSION: &str = "dotfiles.dotfiles-git-tools-0.0.1";

/// Tool names that used to be hardlinked to `cmd`. `file` shadowed /usr/bin/file
const RETIRED_CMD_TOOLS: &[&str] = &["file"];

pub(super) struct LinkSpec {
    pub(super) source: PathBuf,
    pub(super) target: PathBuf,
}

pub(crate) fn config(sh: &Shell) -> Result<()> {
    if let Os::MacOS = Os::current() {
        println!("{}", "installing osx defaults".green());
        let osx_defaults = OsxDefaults {}.render()?;
        create_and_run_file(sh, &osx_defaults, "osx_defaults.zsh")?;
        setup_ghostty_terminfo(sh)?;
    }

    zed_extensions::sync_grammars(sh);
    setup_config_and_dotfiles(sh)?;
    install_vscode_extensions(sh)?;
    create_gitconfig_local(sh)?;
    configure_cargo_dev_profile(sh)?;
    create_hardlinks(sh)?;
    refresh_registered_packs(sh);
    reload_configs(sh);

    Ok(())
}

pub(super) fn create_hardlinks(sh: &Shell) -> Result<()> {
    let home = fsutil::home_dir()?;
    create_hardlinks_in_bin_dir(sh, &home.join(".local/bin"))
}

pub(super) fn create_hardlinks_in_bin_dir(sh: &Shell, bin_dir: &Path) -> Result<()> {
    let cmd_path = bin_dir.join("cmd");
    if !sh.path_exists(&cmd_path) {
        return Ok(());
    }

    // runs before relinking, while stale links still share the previous binary's inode
    remove_retired_hardlinks(bin_dir)?;

    for (tool, _) in CMD_TOOLS {
        if *tool == "cmd" {
            continue;
        }

        let tool_path = bin_dir.join(tool);
        fsutil::remove_existing_path(&tool_path)?;
        sh.hard_link(&cmd_path, &tool_path)?;
    }

    Ok(())
}

/// Removes hardlinks for tools dropped from `CMD_TOOLS`. A retired name is only removed
/// when it shares an inode with `cmd` or a current tool link, so an unrelated binary
/// with the same name is never touched
fn remove_retired_hardlinks(bin_dir: &Path) -> Result<()> {
    let cmd_inodes = CMD_TOOLS
        .iter()
        .filter_map(|(tool, _)| fs::symlink_metadata(bin_dir.join(tool)).ok())
        .filter(|metadata| metadata.is_file())
        .map(|metadata| (metadata.dev(), metadata.ino()))
        .collect::<HashSet<_>>();

    for tool in RETIRED_CMD_TOOLS {
        let tool_path = bin_dir.join(tool);
        let Ok(metadata) = fs::symlink_metadata(&tool_path) else {
            continue;
        };

        if metadata.is_file() && cmd_inodes.contains(&(metadata.dev(), metadata.ino())) {
            fs::remove_file(&tool_path)?;
        }
    }

    Ok(())
}

fn reload_configs(sh: &Shell) {
    let Ok(home) = fsutil::home_dir() else {
        return;
    };

    let tmux_conf = home.join(".tmux.conf");
    if cmd!(sh, "tmux source-file {tmux_conf}")
        .quiet()
        .run()
        .is_ok()
    {
        println!("{}", "reloaded tmux config".green());
    }
}

fn refresh_registered_packs(sh: &Shell) {
    if let Err(err) = crate::cmd::pack::refresh_registered_packs(sh) {
        println!("{} {err}", "failed to refresh registered packs:".yellow());
    }
}

fn setup_config_and_dotfiles(sh: &Shell) -> Result<()> {
    let home = fsutil::home_dir()?;
    let dotfiles_dir = crate::dotfiles_dir()?;

    println!("{}", "setting up zsh_plugins.zsh file...".green());
    let antidote_script = include_str!("../../../scripts/antidote.zsh");

    {
        let dotfiles_dir = dotfiles_dir
            .to_str()
            .ok_or_else(|| eyre!("invalid path: {}", dotfiles_dir.display()))?;
        let _dir = sh.push_env("DOTFILES_DIR", dotfiles_dir);
        cmd!(sh, "zsh -c {antidote_script}").quiet().run()?;
    }

    let config_dir = home.join(".config");
    if !sh.path_exists(&config_dir) {
        sh.create_dir(&config_dir)?;
    }

    link_home(sh, &home, &dotfiles_dir)?;

    for config_dir in antigravity_config_dirs(&home)? {
        write_antigravity_skills_manifest(&home, &config_dir)?;
    }

    if has_tool(sh, "tmux") {
        install_tpm(sh, &home)?;
    }

    Ok(())
}

fn link_home(sh: &Shell, home: &Path, dotfiles_dir: &Path) -> Result<()> {
    shell::sync(home, dotfiles_dir)?.report();
    prune_managed_dir_entries(home, dotfiles_dir)?;

    for spec in build_link_specs(home, dotfiles_dir)? {
        if sync_symlink(sh, &spec.source, &spec.target)? == SyncSymlinkOutcome::SkippedBrokenSource
        {
            println!(
                "{} {}",
                "skipping broken symlink source".yellow(),
                spec.source.display().to_string().blue()
            );
        }
    }

    Ok(())
}

/// Antigravity's global config dirs: the standalone CLI's `~/.gemini/config`
/// and the `config` dir of every T3 provider instance that exists right now, so
/// a provider T3 creates later gets its links on the next `cmd config`
fn antigravity_config_dirs(home: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = vec![home.join(".gemini/config")];

    let entries = match fs::read_dir(home.join(T3_ANTIGRAVITY_PROVIDERS_DIR)) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(dirs),
        Err(err) => return Err(err.into()),
    };

    let mut providers = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            providers.push(entry.path().join("config"));
        }
    }

    providers.sort();
    dirs.extend(providers);
    Ok(dirs)
}

/// Points Antigravity at `~/.agents/skills` with an absolute path, because it
/// skips manifest entries written as `~/...` even though its docs allow them,
/// and home differs between the Mac and Linux machines
fn write_antigravity_skills_manifest(home: &Path, config_dir: &Path) -> Result<()> {
    let skills = home.join(".agents/skills");
    let skills = skills
        .to_str()
        .ok_or_else(|| eyre!("invalid path: {}", skills.display()))?;

    let manifest = serde_json::json!({ "entries": [{ "path": skills }] });
    let target = config_dir.join("skills.json");

    // drop a symlink left by an earlier setup so the write cannot land in its source
    if fs::symlink_metadata(&target).is_ok_and(|metadata| metadata.is_symlink()) {
        fsutil::remove_existing_path(&target)?;
    }

    fsutil::ensure_parent_dir(&target)?;
    fs::write(&target, format!("{manifest:#}\n"))?;
    Ok(())
}

fn build_link_specs(home: &Path, dotfiles_dir: &Path) -> Result<Vec<LinkSpec>> {
    let mut specs = DOTFILES
        .iter()
        .map(|filename| LinkSpec {
            source: dotfiles_dir.join(filename),
            target: home.join(format!(".{filename}")),
        })
        .collect::<Vec<_>>();

    specs.extend(CONFIG_FILE_OR_DIR.iter().map(|filename| LinkSpec {
        source: dotfiles_dir.join("config").join(filename),
        target: home.join(format!(".config/{filename}")),
    }));

    if let Os::MacOS = Os::current() {
        specs.extend(
            MAC_ONLY_CUSTOM_CONFIG_OR_DIR
                .iter()
                .map(|(src, dest)| LinkSpec {
                    source: dotfiles_dir.join(src),
                    target: home.join(dest),
                }),
        );
    }

    specs.extend(CUSTOM_CONFIG_OR_DIR.iter().map(|(src, dest)| LinkSpec {
        source: dotfiles_dir.join(src),
        target: home.join(dest),
    }));

    for config_dir in antigravity_config_dirs(home)? {
        specs.push(LinkSpec {
            source: dotfiles_dir.join(ANTIGRAVITY_RULES),
            target: config_dir.join("GEMINI.md"),
        });
        specs.push(LinkSpec {
            source: dotfiles_dir.join(ANTIGRAVITY_HOOKS),
            target: config_dir.join("hooks.json"),
        });
    }

    let zed_debug_target = match Os::current() {
        Os::MacOS => home.join("Library/Application Support/Zed/debug.json"),
        Os::Linux => home.join(".config/zed/debug.json"),
    };
    specs.push(LinkSpec {
        source: dotfiles_dir.join("zed/debug.json"),
        target: zed_debug_target,
    });
    specs.extend(zed_extensions::link_specs(
        home,
        dotfiles_dir,
        Os::current(),
    )?);

    let vscode_user_dir = vscode_user_dir(home);
    specs.push(LinkSpec {
        source: dotfiles_dir.join("vscode/settings.json"),
        target: vscode_user_dir.join("settings.json"),
    });
    specs.push(LinkSpec {
        source: dotfiles_dir.join("vscode/keybindings.json"),
        target: vscode_user_dir.join("keybindings.json"),
    });

    for managed in CUSTOM_CONFIG_DIR_ENTRIES {
        let src_dir = dotfiles_dir.join(managed.source);
        let dest_dir = home.join(managed.target);

        for entry in fs::read_dir(&src_dir)? {
            let entry = entry?;
            let name = entry.file_name();
            if managed
                .exclude
                .iter()
                .any(|excluded| name.as_os_str() == *excluded)
            {
                continue;
            }

            specs.push(LinkSpec {
                source: entry.path(),
                target: dest_dir.join(name),
            });
        }
    }

    Ok(specs)
}

fn vscode_user_dir(home: &Path) -> PathBuf {
    match Os::current() {
        Os::MacOS => home.join("Library/Application Support/Code/User"),
        Os::Linux => home.join(".config/Code/User"),
    }
}

fn install_vscode_extensions(sh: &Shell) -> Result<()> {
    if !has_tool(sh, "code") {
        return Ok(());
    }

    install_vscode_marketplace_extensions(sh)?;
    install_local_vscode_extension(
        &crate::dotfiles_dir()?.join("vscode/extensions/dotfiles-git-tools"),
        &local_vscode_extension_dir(&fsutil::home_dir()?),
    )?;

    Ok(())
}

fn install_vscode_marketplace_extensions(sh: &Shell) -> Result<()> {
    let extension_file = crate::dotfiles_dir()?.join("vscode/extensions.txt");
    if !extension_file.exists() {
        return Ok(());
    }

    let desired_extensions = parse_vscode_extensions(&fs::read_to_string(extension_file)?);
    if desired_extensions.is_empty() {
        return Ok(());
    }

    let installed_extensions =
        parse_vscode_extensions(&cmd!(sh, "code --list-extensions").quiet().read()?);
    let installed_extensions = installed_extensions.into_iter().collect::<HashSet<_>>();

    for extension in desired_extensions {
        if installed_extensions.contains(&extension) {
            continue;
        }

        println!("installing VS Code extension {}", extension.green());
        cmd!(sh, "code --install-extension {extension}").run()?;
    }

    Ok(())
}

fn local_vscode_extension_dir(home: &Path) -> PathBuf {
    home.join(".vscode/extensions")
        .join(DOTFILES_GIT_TOOLS_EXTENSION)
}

fn install_local_vscode_extension(source: &Path, target: &Path) -> Result<()> {
    if !source.exists() {
        return Ok(());
    }

    let package_json = source.join("package.json");
    let out_dir = source.join("out");
    if !package_json.exists() || !out_dir.exists() {
        return Ok(());
    }

    println!(
        "installing VS Code extension {}",
        DOTFILES_GIT_TOOLS_EXTENSION.green()
    );
    fsutil::remove_existing_path(target)?;
    fs::create_dir_all(target)?;
    fs::copy(package_json, target.join("package.json"))?;
    copy_dir(&out_dir, &target.join("out"))?;

    Ok(())
}

fn copy_dir(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let target_path = target.join(entry.file_name());
        let metadata = fs::symlink_metadata(&source_path)?;
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            copy_dir(&source_path, &target_path)?;
        } else {
            fs::copy(&source_path, target_path)?;
        }
    }

    Ok(())
}

fn parse_vscode_extensions(contents: &str) -> Vec<String> {
    contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn prune_managed_dir_entries(home: &Path, dotfiles_dir: &Path) -> Result<()> {
    for entry in CUSTOM_CONFIG_DIR_ENTRIES {
        let source_dir = dotfiles_dir.join(entry.source);
        let target_dir = home.join(entry.target);
        prune_managed_dir_entry(&source_dir, &target_dir, dotfiles_dir, entry)?;
    }

    Ok(())
}

fn prune_managed_dir_entry(
    source_dir: &Path,
    target_dir: &Path,
    dotfiles_dir: &Path,
    entry: &ManagedDirEntry,
) -> Result<()> {
    let target_metadata = match fs::symlink_metadata(target_dir) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err.into()),
    };

    if !target_metadata.is_dir() || target_metadata.file_type().is_symlink() {
        return Ok(());
    }

    let managed_entries = fs::read_dir(source_dir)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<HashSet<OsString>>>()?;
    let excluded_entries = entry
        .exclude
        .iter()
        .map(|name| OsString::from(*name))
        .collect::<HashSet<_>>();

    for target_entry in fs::read_dir(target_dir)? {
        let target_entry = target_entry?;
        let file_name = target_entry.file_name();
        let is_excluded = excluded_entries.contains(&file_name);
        if managed_entries.contains(&file_name) && !is_excluded {
            continue;
        }

        let target_path = target_entry.path();
        let metadata = fs::symlink_metadata(&target_path)?;
        if !metadata.file_type().is_symlink() {
            continue;
        }

        let link_target = fs::read_link(&target_path)?;
        if is_managed_link_target(&link_target, dotfiles_dir, entry) {
            fsutil::remove_existing_path(&target_path)?;
        }
    }

    Ok(())
}

fn is_managed_link_target(
    link_target: &Path,
    dotfiles_dir: &Path,
    entry: &ManagedDirEntry,
) -> bool {
    link_target.starts_with(dotfiles_dir.join(entry.source))
}

pub(super) fn sync_symlink(sh: &Shell, path: &Path, target: &Path) -> Result<SyncSymlinkOutcome> {
    if is_broken_symlink(path)? {
        clear_link_target(target)?;
        return Ok(SyncSymlinkOutcome::SkippedBrokenSource);
    }

    clear_link_target(target)?;
    fsutil::ensure_parent_dir(target)?;

    cmd!(sh, "ln -s {path} {target}").run()?;
    Ok(SyncSymlinkOutcome::Linked)
}

/// Clears `target` so a link can take its place. A non-empty real directory is
/// renamed to `<target>.bak-<timestamp>` instead of deleted, because a tool can
/// recreate its config dir with state that never reached dotfiles, as when a
/// fresh `~/.claude` holds credentials and session history
fn clear_link_target(target: &Path) -> Result<()> {
    let is_real_dir = fs::symlink_metadata(target)
        .is_ok_and(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink());

    if !is_real_dir || fs::read_dir(target)?.next().is_none() {
        return fsutil::remove_existing_path(target);
    }

    let mut backup = target.as_os_str().to_owned();
    backup.push(
        chrono::Local::now()
            .format(".bak-%Y%m%d-%H%M%S")
            .to_string(),
    );
    let backup = PathBuf::from(backup);

    fs::rename(target, &backup)?;
    println!(
        "{} {} {} {}",
        "moved existing directory".yellow(),
        target.display().to_string().blue(),
        "to".yellow(),
        backup.display().to_string().blue()
    );

    Ok(())
}

fn is_broken_symlink(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(metadata.file_type().is_symlink() && !path.exists()),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

fn install_tpm(sh: &Shell, home: &Path) -> Result<()> {
    let target = home.join(".tmux/plugins/tpm");

    if !sh.path_exists(&target) {
        println!("{}", "tmux package manager not foud".blue());
        println!("{}", "install tmux package manager (TPM)".green());
        cmd!(sh, "git clone https://github.com/tmux-plugins/tpm {target}").run()?;
    }

    Ok(())
}

/// Install Ghostty's xterm-ghostty terminfo entry to ~/.terminfo so it's
/// available to the terminfo library before any shell initialization runs
fn setup_ghostty_terminfo(sh: &Shell) -> Result<()> {
    let ghostty_terminfo = "/Applications/Ghostty.app/Contents/Resources/terminfo";
    if !sh.path_exists(ghostty_terminfo) {
        return Ok(());
    }

    let home = fsutil::home_dir()?;
    if sh.path_exists(home.join(".terminfo/78/xterm-ghostty")) {
        return Ok(());
    }

    println!("{}", "installing ghostty terminfo to ~/.terminfo".green());
    let script = format!("TERMINFO_DIRS='{ghostty_terminfo}' infocmp -x xterm-ghostty | tic -x -");
    cmd!(sh, "sh -c {script}").run()?;

    Ok(())
}

fn create_gitconfig_local(sh: &Shell) -> Result<()> {
    let path = fsutil::home_dir()?.join(".gitconfig.local");
    if sh.path_exists(&path) {
        return Ok(());
    }

    println!("{}", "creating ~/.gitconfig.local".green());
    sh.write_file(&path, "[user]\n  signingkey = CHANGE_THIS\n")?;
    Ok(())
}

/// Ensures `~/.cargo/config.toml` trims dev debug info without disturbing machine-specific keys
fn configure_cargo_dev_profile(sh: &Shell) -> Result<()> {
    let path = fsutil::home_dir()?.join(".cargo/config.toml");
    let existing = if sh.path_exists(&path) {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let merged = merge_cargo_dev_profile(&existing)?;
    if merged == existing {
        return Ok(());
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    println!(
        "{}",
        "updating ~/.cargo/config.toml dev debug profile".green()
    );
    sh.write_file(&path, merged)?;
    Ok(())
}

fn merge_cargo_dev_profile(existing: &str) -> Result<String> {
    let mut doc: DocumentMut = existing
        .parse()
        .map_err(|err| eyre!("~/.cargo/config.toml is not valid TOML: {err}"))?;
    let root = doc.as_table_mut();

    let profile = toml_table_entry(root, "profile")?;
    if profile.is_empty() {
        profile.set_implicit(true);
    }
    let dev = toml_table_entry(profile, "dev")?;
    if dev.get("debug").and_then(Item::as_str) != Some("line-tables-only") {
        dev.insert("debug", toml_edit::value("line-tables-only"));
    }
    let package = toml_table_entry(dev, "package")?;
    if package.is_empty() {
        package.set_implicit(true);
    }
    let wildcard = toml_table_entry(package, "*")?;
    if wildcard.get("debug").and_then(Item::as_bool) != Some(false) {
        wildcard.insert("debug", toml_edit::value(false));
    }

    Ok(doc.to_string())
}

fn toml_table_entry<'a>(parent: &'a mut Table, key: &str) -> Result<&'a mut Table> {
    let item = parent
        .entry(key)
        .or_insert_with(|| Item::Table(Table::new()));
    if let Some(inline) = item.as_inline_table() {
        *item = Item::Table(inline.clone().into_table());
    }
    item.as_table_mut()
        .ok_or_else(|| eyre!("TOML key `{key}` must be a table"))
}

fn create_and_run_file(sh: &Shell, contents: &str, file: &str) -> Result<()> {
    let tmp_dir = sh.create_temp_dir()?;
    let tmp_path = tmp_dir.path().join(file);
    sh.write_file(&tmp_path, contents)?;

    println!("running {}", file.green());
    cmd!(sh, "zsh {tmp_path}").quiet().run()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::tempdir;

    use super::{
        build_link_specs, create_hardlinks_in_bin_dir, link_home, merge_cargo_dev_profile,
        parse_vscode_extensions, prune_managed_dir_entry, write_antigravity_skills_manifest,
        ManagedDirEntry, Os,
    };

    /// Copies the checked-in shell files, because linking also writes through
    /// `~/.claude` and `~/.config/opencode` into the checkout
    fn disposable_checkout(root: &Path) -> PathBuf {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let checkout = root.join("dotfiles");
        for dir in [
            "managed-shell",
            "agents/skills/example",
            "claude",
            "opencode",
        ] {
            fs::create_dir_all(checkout.join(dir)).unwrap();
        }
        for file in [
            "managed-shell/bashrc",
            "managed-shell/zshenv",
            "managed-shell/zshrc",
            "zshenv",
            "gitconfig",
        ] {
            fs::copy(repo.join(file), checkout.join(file)).unwrap();
        }

        checkout
    }

    #[test]
    fn fresh_home_links_checkout_shell_files_without_the_login_profile() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let checkout = disposable_checkout(dir.path());
        let sh = xshell::Shell::new().unwrap();
        fs::create_dir(&home).unwrap();

        for _ in 0..2 {
            link_home(&sh, &home, &checkout).unwrap();
            for file in ["bashrc", "zshenv", "zshrc"] {
                assert_eq!(
                    fs::read_link(home.join(format!(".{file}"))).unwrap(),
                    checkout.join("managed-shell").join(file)
                );
            }
        }
        for name in [
            ".profile",
            ".bash_profile",
            ".config/hostctl/environment.sh",
        ] {
            assert!(fs::symlink_metadata(home.join(name)).is_err());
        }
    }

    #[test]
    fn routine_linking_keeps_existing_shell_files_and_still_syncs_other_config() {
        use std::os::unix::fs::symlink;

        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let checkout = disposable_checkout(dir.path());
        let sh = xshell::Shell::new().unwrap();
        fs::create_dir(&home).unwrap();
        fs::write(home.join(".bashrc"), "local\n").unwrap();
        symlink(checkout.join("zshenv"), home.join(".zshenv")).unwrap();
        symlink(checkout.join("zshrc"), home.join(".zshrc")).unwrap();
        symlink("stale", home.join(".gitconfig")).unwrap();

        link_home(&sh, &home, &checkout).unwrap();

        assert_eq!(fs::read_to_string(home.join(".bashrc")).unwrap(), "local\n");
        for file in ["zshenv", "zshrc", "gitconfig"] {
            assert_eq!(
                fs::read_link(home.join(format!(".{file}"))).unwrap(),
                checkout.join(file)
            );
        }
    }

    #[test]
    fn relinking_retires_stale_file_link_but_keeps_unrelated_file() {
        let sh = xshell::Shell::new().unwrap();

        // stale install: btx and file still share the previous binary, cmd is a fresh inode
        let stale = tempdir().unwrap();
        let bin = stale.path();
        fs::write(bin.join("old-cmd"), "old").unwrap();
        fs::hard_link(bin.join("old-cmd"), bin.join("btx")).unwrap();
        fs::hard_link(bin.join("old-cmd"), bin.join("file")).unwrap();
        fs::remove_file(bin.join("old-cmd")).unwrap();
        fs::write(bin.join("cmd"), "new").unwrap();

        create_hardlinks_in_bin_dir(&sh, bin).unwrap();

        assert!(!bin.join("file").exists());
        assert_eq!(fs::read_to_string(bin.join("btx")).unwrap(), "new");

        // an unrelated `file` that never shared an inode with cmd stays put
        let unrelated = tempdir().unwrap();
        let bin = unrelated.path();
        fs::write(bin.join("cmd"), "new").unwrap();
        fs::write(bin.join("file"), "someone else's file").unwrap();

        create_hardlinks_in_bin_dir(&sh, bin).unwrap();

        assert_eq!(
            fs::read_to_string(bin.join("file")).unwrap(),
            "someone else's file"
        );
    }

    #[test]
    fn keeps_unmanaged_entries_in_target_dir() {
        let dir = tempdir().unwrap();
        let dotfiles_dir = dir.path().join("dotfiles");
        let source_dir = dotfiles_dir.join("agents/skills");
        let target_dir = dir.path().join("target");
        let unmanaged_dir = target_dir.join("figma");

        fs::create_dir_all(&source_dir).unwrap();
        fs::create_dir_all(&target_dir).unwrap();
        fs::create_dir(&unmanaged_dir).unwrap();

        let entry = ManagedDirEntry {
            source: "agents/skills",
            target: ".codex/skills",
            exclude: &[],
        };

        prune_managed_dir_entry(&source_dir, &target_dir, &dotfiles_dir, &entry).unwrap();

        assert!(unmanaged_dir.is_dir());
    }

    #[test]
    fn keeps_codex_and_claude_global_skills_in_sync() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let dotfiles_dir = dir.path().join("dotfiles");
        let skills_dir = dotfiles_dir.join("agents/skills");

        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents")).unwrap();
        fs::create_dir_all(skills_dir.join("git-commit")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/snippets")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/themes")).unwrap();
        fs::write(dotfiles_dir.join("zed/settings.json"), "{}").unwrap();
        fs::write(dotfiles_dir.join("zed/keymap.json"), "[]").unwrap();
        fs::write(dotfiles_dir.join("zed/tasks.json"), "[]").unwrap();
        fs::write(dotfiles_dir.join("zed/debug.json"), "[]").unwrap();

        let specs = build_link_specs(&home, &dotfiles_dir).unwrap();

        assert!(specs.iter().any(|spec| {
            spec.source == skills_dir.join("git-commit")
                && spec.target == home.join(".codex/skills/git-commit")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == skills_dir.join("git-commit")
                && spec.target == home.join(".claude/skills/git-commit")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == skills_dir && spec.target == home.join(".agents/skills")
        }));
    }

    #[test]
    fn links_gemini_rules_into_cli_and_every_t3_antigravity_provider() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let dotfiles_dir = dir.path().join("dotfiles");
        let providers = home.join(".t3/userdata/providers/antigravity");

        fs::create_dir_all(providers.join("instance-a")).unwrap();
        fs::create_dir_all(providers.join("instance-b")).unwrap();
        // a stray file next to the instance dirs is not a provider
        fs::write(providers.join("notes.txt"), "").unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents/skills")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/snippets")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/themes")).unwrap();

        let specs = build_link_specs(&home, &dotfiles_dir).unwrap();
        let rules = dotfiles_dir.join("agents/GEMINI.md");
        let mut rule_targets = specs
            .iter()
            .filter(|spec| spec.source == rules)
            .map(|spec| spec.target.clone())
            .collect::<Vec<_>>();
        rule_targets.sort();

        let mut expected = vec![
            home.join(".gemini/config/GEMINI.md"),
            providers.join("instance-a/config/GEMINI.md"),
            providers.join("instance-b/config/GEMINI.md"),
        ];
        expected.sort();
        assert_eq!(rule_targets, expected);

        let hooks = dotfiles_dir.join("antigravity/hooks.json");
        let mut hook_targets = specs
            .iter()
            .filter(|spec| spec.source == hooks)
            .map(|spec| spec.target.clone())
            .collect::<Vec<_>>();
        hook_targets.sort();

        let mut expected_hooks = vec![
            home.join(".gemini/config/hooks.json"),
            providers.join("instance-a/config/hooks.json"),
            providers.join("instance-b/config/hooks.json"),
        ];
        expected_hooks.sort();
        assert_eq!(hook_targets, expected_hooks);
    }

    #[test]
    fn skills_manifest_uses_an_absolute_path_and_replaces_a_symlink() {
        use std::os::unix::fs::symlink;

        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let config_dir = home.join(".gemini/config");
        let old_source = dir.path().join("old-skills.json");

        fs::create_dir_all(&config_dir).unwrap();
        fs::write(&old_source, "old").unwrap();
        symlink(&old_source, config_dir.join("skills.json")).unwrap();

        write_antigravity_skills_manifest(&home, &config_dir).unwrap();

        let manifest = config_dir.join("skills.json");
        assert!(!manifest.is_symlink());
        assert_eq!(fs::read_to_string(&old_source).unwrap(), "old");

        let manifest: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(manifest).unwrap()).unwrap();
        let skills = home.join(".agents/skills");
        assert_eq!(manifest["entries"][0]["path"], skills.to_str().unwrap());
    }

    #[test]
    fn prunes_excluded_managed_symlinks_from_target_dir() {
        use std::os::unix::fs::symlink;

        let dir = tempdir().unwrap();
        let dotfiles_dir = dir.path().join("dotfiles");
        let source_dir = dotfiles_dir.join("agents/skills");
        let target_dir = dir.path().join("target");
        let excluded_source = source_dir.join("excluded");
        let excluded_target = target_dir.join("excluded");
        let kept_source = source_dir.join("git-commit");
        let kept_target = target_dir.join("git-commit");

        fs::create_dir_all(&excluded_source).unwrap();
        fs::create_dir_all(&kept_source).unwrap();
        fs::create_dir_all(&target_dir).unwrap();
        symlink(&excluded_source, &excluded_target).unwrap();
        symlink(&kept_source, &kept_target).unwrap();

        let entry = ManagedDirEntry {
            source: "agents/skills",
            target: ".codex/skills",
            exclude: &["excluded"],
        };

        prune_managed_dir_entry(&source_dir, &target_dir, &dotfiles_dir, &entry).unwrap();

        assert!(!excluded_target.exists());
        assert!(kept_target.is_symlink());
    }

    #[test]
    fn includes_general_agent_files_for_managed_targets() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let dotfiles_dir = dir.path().join("dotfiles");
        let agents_dir = dotfiles_dir.join("agents");

        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&agents_dir).unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents/skills")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/snippets")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/themes")).unwrap();
        fs::write(agents_dir.join("AGENTS.md"), "agents").unwrap();
        fs::write(agents_dir.join("commit-message-guide.md"), "guide").unwrap();
        fs::write(dotfiles_dir.join("zed/settings.json"), "{}").unwrap();
        fs::write(dotfiles_dir.join("zed/keymap.json"), "[]").unwrap();
        fs::write(dotfiles_dir.join("zed/tasks.json"), "[]").unwrap();
        fs::write(dotfiles_dir.join("zed/debug.json"), "[]").unwrap();

        let specs = build_link_specs(&home, &dotfiles_dir).unwrap();

        assert!(specs.iter().any(|spec| {
            spec.source == agents_dir.join("AGENTS.md")
                && spec.target == home.join(".agents/AGENTS.md")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == agents_dir.join("commit-message-guide.md")
                && spec.target == home.join(".agents/commit-message-guide.md")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == agents_dir.join("AGENTS.md")
                && spec.target == home.join(".codex/AGENTS.md")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("codex/keybindings.json")
                && spec.target == home.join(".codex/keybindings.json")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == agents_dir.join("AGENTS.md")
                && spec.target == home.join(".config/opencode/AGENTS.md")
        }));
        // the whole claude dir is linked, which deploys claude/CLAUDE.md to ~/.claude/CLAUDE.md
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("claude") && spec.target == home.join(".claude")
        }));
        assert!(!specs
            .iter()
            .any(|spec| spec.target == home.join(".codex/config.base.toml")));
        assert!(!specs
            .iter()
            .any(|spec| spec.target == home.join(".codex/config-groups")));
    }

    #[test]
    fn includes_zed_config_files() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let dotfiles_dir = dir.path().join("dotfiles");

        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents/skills")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/snippets")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/themes")).unwrap();
        fs::write(dotfiles_dir.join("zed/settings.json"), "{}").unwrap();
        fs::write(dotfiles_dir.join("zed/keymap.json"), "[]").unwrap();
        fs::write(dotfiles_dir.join("zed/tasks.json"), "[]").unwrap();
        fs::write(dotfiles_dir.join("zed/debug.json"), "[]").unwrap();
        fs::create_dir_all(dotfiles_dir.join("zed/extensions/feruscad")).unwrap();
        fs::write(
            dotfiles_dir.join("zed/extensions/feruscad/extension.toml"),
            "id = \"feruscad\"\n",
        )
        .unwrap();

        let specs = build_link_specs(&home, &dotfiles_dir).unwrap();

        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/settings.json")
                && spec.target == home.join(".config/zed/settings.json")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/keymap.json")
                && spec.target == home.join(".config/zed/keymap.json")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/tasks.json")
                && spec.target == home.join(".config/zed/tasks.json")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/snippets")
                && spec.target == home.join(".config/zed/snippets")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/themes")
                && spec.target == home.join(".config/zed/themes")
        }));

        let expected_debug_target = match Os::current() {
            Os::MacOS => home.join("Library/Application Support/Zed/debug.json"),
            Os::Linux => home.join(".config/zed/debug.json"),
        };
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/debug.json")
                && spec.target == expected_debug_target
        }));

        let expected_feruscad_target = match Os::current() {
            Os::MacOS => home.join("Library/Application Support/Zed/extensions/installed/feruscad"),
            Os::Linux => home.join(".local/share/zed/extensions/installed/feruscad"),
        };
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("zed/extensions/feruscad")
                && spec.target == expected_feruscad_target
        }));
    }

    #[test]
    fn includes_vscode_config_files() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let dotfiles_dir = dir.path().join("dotfiles");

        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents")).unwrap();
        fs::create_dir_all(dotfiles_dir.join("agents/skills")).unwrap();

        let specs = build_link_specs(&home, &dotfiles_dir).unwrap();

        let expected_user_dir = match Os::current() {
            Os::MacOS => home.join("Library/Application Support/Code/User"),
            Os::Linux => home.join(".config/Code/User"),
        };
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("vscode/settings.json")
                && spec.target == expected_user_dir.join("settings.json")
        }));
        assert!(specs.iter().any(|spec| {
            spec.source == dotfiles_dir.join("vscode/keybindings.json")
                && spec.target == expected_user_dir.join("keybindings.json")
        }));
    }

    #[test]
    fn parses_vscode_extensions_without_empty_lines_or_comments() {
        let extensions = parse_vscode_extensions(
            "
            rust-lang.rust-analyzer
            # disabled.extension

            openai.chatgpt
            ",
        );

        assert_eq!(
            extensions,
            vec![
                "rust-lang.rust-analyzer".to_owned(),
                "openai.chatgpt".to_owned()
            ]
        );
    }

    #[test]
    fn merges_cargo_dev_profile_preserving_existing_settings() {
        let existing = "\
# machine settings
[build]
jobs = 6
";
        let merged = merge_cargo_dev_profile(existing).unwrap();
        assert!(merged.contains("# machine settings"));
        assert!(merged.contains("jobs = 6"));
        assert!(merged.contains("[profile.dev]\ndebug = \"line-tables-only\""));
        assert!(merged.contains("[profile.dev.package.\"*\"]\ndebug = false"));
        assert_eq!(merge_cargo_dev_profile(&merged).unwrap(), merged);
    }
}
