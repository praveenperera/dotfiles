use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use colored::Colorize;
use eyre::{eyre, Result, WrapErr};
use serde::Deserialize;
use xshell::{cmd, Shell};

use crate::fsutil;
use crate::os::Os;

use super::link::LinkSpec;

const ZED_EXTENSIONS_DIR: &str = "zed/extensions";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct ExtensionManifest {
    id: String,
    #[serde(default)]
    grammars: BTreeMap<String, GrammarManifest>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct GrammarManifest {
    repository: String,
    rev: String,
    path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LocalZedExtension {
    id: String,
    source_dir: PathBuf,
    grammars: BTreeMap<String, GrammarManifest>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum GrammarSyncOutcome {
    UpToDate,
    Compiled,
    MissingWasiSdk,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GrammarBuildState {
    UpToDate,
    NeedsCheckout,
    NeedsCompile,
}

/// Returns Zed's platform-specific extensions directory
pub(super) fn extensions_dir(home: &Path, os: Os) -> PathBuf {
    match os {
        Os::MacOS => home.join("Library/Application Support/Zed/extensions"),
        Os::Linux => home.join(".local/share/zed/extensions"),
    }
}

/// Builds symlink specs for every local Zed extension under `zed/extensions/`
///
/// Zed treats symlinked entries in `extensions/installed/` as dev extensions,
/// rebuilds `index.json` when `installed/` mtime advances, and will not overwrite
/// them from the public extension registry
pub(super) fn link_specs(home: &Path, dotfiles_dir: &Path, os: Os) -> Result<Vec<LinkSpec>> {
    let installed_dir = extensions_dir(home, os).join("installed");
    let extensions = discover(dotfiles_dir)?;

    Ok(extensions
        .into_iter()
        .map(|ext| LinkSpec {
            source: ext.source_dir,
            target: installed_dir.join(&ext.id),
        })
        .collect())
}

/// Compiles Tree-sitter Wasm grammars for local Zed extensions when `wasi-sdk` is
/// already available locally, and otherwise prints a one-time rebuild hint
pub(super) fn sync_grammars(sh: &Shell) {
    let Ok(home) = fsutil::home_dir() else {
        return;
    };
    let Ok(dotfiles_dir) = crate::dotfiles_dir() else {
        return;
    };

    let extensions = match discover(&dotfiles_dir) {
        Ok(extensions) => extensions,
        Err(err) => {
            println!("{} {err}", "failed to inspect Zed extensions:".yellow());
            return;
        }
    };

    if extensions.is_empty() {
        return;
    }

    let wasi_clang = find_wasi_sdk_clang(&home, Os::current());
    for extension in &extensions {
        for (grammar_name, grammar) in &extension.grammars {
            match sync_grammar(sh, extension, grammar_name, grammar, wasi_clang.as_deref()) {
                Ok(GrammarSyncOutcome::UpToDate) => {}
                Ok(GrammarSyncOutcome::Compiled) => {
                    println!(
                        "compiled Zed grammar {} for {}",
                        grammar_name.green(),
                        extension.id.green()
                    );
                }
                Ok(GrammarSyncOutcome::MissingWasiSdk) => {
                    println!(
                        "{} Zed grammar `{}` for `{}` is not built yet; open Zed Extensions and click Rebuild on `{}` once",
                        "note:".blue(),
                        grammar_name,
                        extension.id,
                        extension.id
                    );
                }
                Err(err) => {
                    println!(
                        "{} failed to compile Zed grammar `{grammar_name}` for `{}`: {err}",
                        "warning:".yellow(),
                        extension.id
                    );
                }
            }
        }
    }
}

fn discover(dotfiles_dir: &Path) -> Result<Vec<LocalZedExtension>> {
    let root = dotfiles_dir.join(ZED_EXTENSIONS_DIR);
    let entries = match fs::read_dir(&root) {
        Ok(entries) => entries,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };

    let mut extensions = Vec::new();
    for entry in entries {
        let entry = entry?;
        let source_dir = entry.path();
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let manifest_path = source_dir.join("extension.toml");
        if !manifest_path.is_file() {
            continue;
        }

        let content = fs::read_to_string(&manifest_path)
            .wrap_err_with(|| format!("reading {}", manifest_path.display()))?;
        let manifest: ExtensionManifest = toml::from_str(&content)
            .wrap_err_with(|| format!("parsing {}", manifest_path.display()))?;

        validate_single_segment(&manifest.id, "extension id")?;
        for grammar_name in manifest.grammars.keys() {
            validate_single_segment(grammar_name, "grammar name")?;
        }

        extensions.push(LocalZedExtension {
            id: manifest.id,
            source_dir,
            grammars: manifest.grammars,
        });
    }

    extensions.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(extensions)
}

fn validate_single_segment(name: &str, label: &str) -> Result<()> {
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) if !name.is_empty() => Ok(()),
        _ => Err(eyre!("invalid {label}: `{name}`")),
    }
}

fn find_wasi_sdk_clang(home: &Path, os: Os) -> Option<PathBuf> {
    if let Some(sdk_path) = std::env::var_os("WASI_SDK_PATH").filter(|path| !path.is_empty()) {
        let clang = PathBuf::from(sdk_path).join("bin/clang");
        if clang.is_file() {
            return Some(clang);
        }
    }

    let zed_cached = extensions_dir(home, os).join("build/wasi-sdk/bin/clang");
    zed_cached.is_file().then_some(zed_cached)
}

fn sync_grammar(
    sh: &Shell,
    extension: &LocalZedExtension,
    grammar_name: &str,
    grammar: &GrammarManifest,
    wasi_clang: Option<&Path>,
) -> Result<GrammarSyncOutcome> {
    let grammars_dir = extension.source_dir.join("grammars");
    let repo_dir = grammars_dir.join(grammar_name);
    let wasm_path = grammars_dir.join(format!("{grammar_name}.wasm"));

    let state = grammar_build_state(sh, &repo_dir, &wasm_path, grammar);
    if state == GrammarBuildState::UpToDate {
        return Ok(GrammarSyncOutcome::UpToDate);
    }

    let Some(clang_path) = wasi_clang else {
        return Ok(GrammarSyncOutcome::MissingWasiSdk);
    };

    if state == GrammarBuildState::NeedsCheckout {
        checkout_grammar_repo(sh, &repo_dir, &grammar.repository, &grammar.rev)?;
    }

    let base_grammar_path = grammar
        .path
        .as_ref()
        .map(|subpath| repo_dir.join(subpath))
        .unwrap_or_else(|| repo_dir.clone());
    let src_dir = base_grammar_path.join("src");
    let parser_c = src_dir.join("parser.c");
    if !parser_c.is_file() {
        return Err(eyre!("missing parser source at {}", parser_c.display()));
    }
    let scanner_c = src_dir.join("scanner.c");

    compile_grammar_wasm(
        sh,
        clang_path,
        grammar_name,
        &src_dir,
        &parser_c,
        &scanner_c,
        &wasm_path,
    )?;

    Ok(GrammarSyncOutcome::Compiled)
}

fn grammar_build_state(
    sh: &Shell,
    repo_dir: &Path,
    wasm_path: &Path,
    grammar: &GrammarManifest,
) -> GrammarBuildState {
    let git_dir = repo_dir.join(".git");
    if !git_dir.exists() {
        return GrammarBuildState::NeedsCheckout;
    }

    let current_rev = cmd!(sh, "git --git-dir {git_dir} rev-parse HEAD")
        .quiet()
        .read()
        .ok()
        .map(|rev| rev.trim().to_owned());
    if current_rev.as_deref() != Some(grammar.rev.as_str()) {
        return GrammarBuildState::NeedsCheckout;
    }

    let base_grammar_path = grammar
        .path
        .as_ref()
        .map(|subpath| repo_dir.join(subpath))
        .unwrap_or_else(|| repo_dir.to_path_buf());
    let src_dir = base_grammar_path.join("src");
    let parser_c = src_dir.join("parser.c");
    let scanner_c = src_dir.join("scanner.c");

    if wasm_newer_than_sources(wasm_path, &parser_c, &scanner_c) {
        GrammarBuildState::UpToDate
    } else {
        GrammarBuildState::NeedsCompile
    }
}

fn wasm_newer_than_sources(wasm_path: &Path, parser_c: &Path, scanner_c: &Path) -> bool {
    let Ok(wasm_mtime) = file_mtime(wasm_path) else {
        return false;
    };
    let Ok(parser_mtime) = file_mtime(parser_c) else {
        return false;
    };
    if wasm_mtime < parser_mtime {
        return false;
    }

    if scanner_c.is_file() {
        let Ok(scanner_mtime) = file_mtime(scanner_c) else {
            return false;
        };
        if wasm_mtime < scanner_mtime {
            return false;
        }
    }

    true
}

fn file_mtime(path: &Path) -> Result<SystemTime> {
    Ok(fs::metadata(path)?.modified()?)
}

fn run_quiet(command: xshell::Cmd<'_>) -> Result<()> {
    let output = command.quiet().ignore_status().output()?;
    if output.status.success() {
        return Ok(());
    }

    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    if stderr.is_empty() {
        Err(eyre!("command exited with {}", output.status))
    } else {
        Err(eyre!("{stderr}"))
    }
}

/// Checks out the grammar repo using the same git layout as Zed's
/// `ExtensionBuilder::checkout_repo`, so Zed's Rebuild button stays compatible
fn checkout_grammar_repo(sh: &Shell, directory: &Path, url: &str, rev: &str) -> Result<()> {
    let git_dir = directory.join(".git");

    if directory.exists() {
        if !git_dir.exists() {
            run_quiet(cmd!(sh, "git init {directory}"))?;
            run_quiet(cmd!(sh, "git --git-dir {git_dir} remote add origin {url}"))?;
        } else {
            let origin = cmd!(sh, "git --git-dir {git_dir} remote get-url origin")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .quiet()
                .read();
            match origin {
                Ok(existing) if existing.trim() == url => {}
                Ok(existing) => {
                    return Err(eyre!(
                        "grammar directory {} already exists with remote `{}` instead of `{url}`",
                        directory.display(),
                        existing.trim()
                    ));
                }
                Err(_) => {
                    run_quiet(cmd!(sh, "git --git-dir {git_dir} remote add origin {url}"))?;
                }
            }
        }
    } else {
        fs::create_dir_all(directory)?;
        run_quiet(cmd!(sh, "git init {directory}"))?;
        run_quiet(cmd!(sh, "git --git-dir {git_dir} remote add origin {url}"))?;
    }

    let fetch_result = run_quiet(cmd!(
        sh,
        "git --git-dir {git_dir} fetch --depth 1 origin {rev}"
    ));
    if let Err(checkout_err) = run_quiet(cmd!(sh, "git -C {directory} checkout --detach {rev}")) {
        if let Err(fetch_err) = fetch_result {
            return Err(eyre!(
                "fetching revision {rev} from {url} failed: {fetch_err}"
            ));
        }
        return Err(checkout_err)
            .wrap_err_with(|| format!("checking out revision {rev} in {}", directory.display()));
    }

    Ok(())
}

/// Compiles a Tree-sitter grammar to Wasm with the exact flags Zed's
/// `ExtensionBuilder::compile_grammar` uses
fn compile_grammar_wasm(
    sh: &Shell,
    clang_path: &Path,
    grammar_name: &str,
    src_dir: &Path,
    parser_c: &Path,
    scanner_c: &Path,
    wasm_path: &Path,
) -> Result<()> {
    fsutil::ensure_parent_dir(wasm_path)?;
    let export_flag = format!("-Wl,--export=tree_sitter_{grammar_name}");
    let tmp_wasm = wasm_path.with_extension("wasm.tmp");

    let mut command = cmd!(
        sh,
        "{clang_path} -fPIC -shared -Os {export_flag} -Wl,--max-memory=4294967296 -o {tmp_wasm} -I {src_dir} {parser_c}"
    );
    if scanner_c.is_file() {
        command = command.arg(scanner_c);
    }

    run_quiet(command).wrap_err_with(|| {
        format!(
            "compiling {grammar_name} grammar with {}",
            clang_path.display()
        )
    })?;
    fs::rename(&tmp_wasm, wasm_path)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::{Path, PathBuf};

    use tempfile::tempdir;
    use xshell::{cmd, Shell};

    use super::{
        discover, extensions_dir, link_specs, run_quiet, sync_grammar, GrammarSyncOutcome, Os,
    };

    fn init_grammar_repo(sh: &Shell, dir: &Path, parser_body: &str) -> String {
        let src_dir = dir.join("editors/tree-sitter-feruscad/src");
        fs::create_dir_all(&src_dir).unwrap();
        fs::write(src_dir.join("parser.c"), parser_body).unwrap();

        run_quiet(cmd!(sh, "git init {dir}")).unwrap();
        run_quiet(cmd!(sh, "git -C {dir} config user.name Test")).unwrap();
        run_quiet(cmd!(sh, "git -C {dir} config user.email test@example.com")).unwrap();
        run_quiet(cmd!(sh, "git -C {dir} config commit.gpgsign false")).unwrap();
        run_quiet(cmd!(sh, "git -C {dir} add .")).unwrap();
        run_quiet(cmd!(sh, "git -C {dir} commit -m initial")).unwrap();
        cmd!(sh, "git -C {dir} rev-parse HEAD")
            .quiet()
            .read()
            .unwrap()
            .trim()
            .to_owned()
    }

    fn write_stub_clang(dir: &Path, log_path: &Path, should_fail: bool) -> PathBuf {
        fs::create_dir_all(dir).unwrap();
        let clang = dir.join("clang");
        let script = if should_fail {
            "#!/bin/sh\necho unexpected clang call >&2\nexit 1\n".to_owned()
        } else {
            format!(
                "#!/bin/sh\nset -eu\nprintf '%s\\n' \"$@\" > \"{}\"\nout=\"\"\nwhile [ $# -gt 0 ]; do\n  if [ \"$1\" = \"-o\" ]; then\n    out=\"$2\"\n    shift 2\n    continue\n  fi\n  shift\ndone\nprintf 'wasm-bytes' > \"$out\"\n",
                log_path.display()
            )
        };
        fs::write(&clang, script).unwrap();
        let mut perms = fs::metadata(&clang).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&clang, perms).unwrap();
        clang
    }

    #[test]
    fn builds_platform_specific_installed_extension_links() {
        let dir = tempdir().unwrap();
        let home = dir.path().join("home");
        let dotfiles = dir.path().join("dotfiles");
        let ext_dir = dotfiles.join("zed/extensions/feruscad");
        fs::create_dir_all(&ext_dir).unwrap();
        fs::write(
            ext_dir.join("extension.toml"),
            "id = \"feruscad\"\nname = \"FerusCAD\"\nversion = \"0.1.0\"\nschema_version = 1\n",
        )
        .unwrap();

        let mac_specs = link_specs(&home, &dotfiles, Os::MacOS).unwrap();
        assert_eq!(mac_specs.len(), 1);
        assert_eq!(mac_specs[0].source, ext_dir);
        assert_eq!(
            mac_specs[0].target,
            home.join("Library/Application Support/Zed/extensions/installed/feruscad")
        );

        let linux_specs = link_specs(&home, &dotfiles, Os::Linux).unwrap();
        assert_eq!(linux_specs.len(), 1);
        assert_eq!(
            linux_specs[0].target,
            home.join(".local/share/zed/extensions/installed/feruscad")
        );
        assert_eq!(
            extensions_dir(&home, Os::MacOS),
            home.join("Library/Application Support/Zed/extensions")
        );
    }

    #[test]
    fn parses_vendored_feruscad_extension_manifest() {
        let dotfiles = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let extensions = discover(dotfiles).unwrap();

        let feruscad = extensions
            .iter()
            .find(|ext| ext.id == "feruscad")
            .expect("feruscad extension must be discovered in dotfiles/zed/extensions");
        let grammar = feruscad
            .grammars
            .get("feruscad")
            .expect("feruscad grammar entry must exist");
        assert_eq!(
            grammar.repository,
            "https://github.com/praveenperera/feruscad"
        );
        assert_eq!(grammar.rev, "9ede4bda96be5cadb33ddff90a74e7bb2048531e");
        assert_eq!(
            grammar.path.as_deref(),
            Some(Path::new("editors/tree-sitter-feruscad"))
        );

        let lang_dir = feruscad.source_dir.join("languages/feruscad");
        let lang_config: toml::Value =
            toml::from_str(&fs::read_to_string(lang_dir.join("config.toml")).unwrap()).unwrap();
        assert_eq!(lang_config["name"].as_str(), Some("FerusCAD"));
        assert_eq!(lang_config["grammar"].as_str(), Some("feruscad"));
        let suffixes = lang_config["path_suffixes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(suffixes, vec!["fcad", "bcad"]);
        assert!(lang_dir.join("highlights.scm").is_file());
        assert!(lang_dir.join("brackets.scm").is_file());
        assert!(lang_dir.join("indents.scm").is_file());
    }

    #[test]
    fn compiles_grammar_skips_when_up_to_date_and_rebuilds_on_rev_bump() {
        let sh = Shell::new().unwrap();
        let dir = tempdir().unwrap();
        let upstream = dir.path().join("upstream");
        let rev1 = init_grammar_repo(
            &sh,
            &upstream,
            "int tree_sitter_feruscad(void) { return 1; }\n",
        );

        let dotfiles = dir.path().join("dotfiles");
        let ext_dir = dotfiles.join("zed/extensions/feruscad");
        fs::create_dir_all(&ext_dir).unwrap();
        let write_manifest = |rev: &str| {
            fs::write(
                ext_dir.join("extension.toml"),
                format!(
                    "id = \"feruscad\"\n\n[grammars.feruscad]\nrepository = \"{}\"\nrev = \"{rev}\"\npath = \"editors/tree-sitter-feruscad\"\n",
                    upstream.display()
                ),
            )
            .unwrap();
        };
        write_manifest(&rev1);

        let args_log = dir.path().join("clang.args");
        let clang = write_stub_clang(dir.path(), &args_log, false);

        // missing wasi-sdk reports gracefully without failing
        let exts = discover(&dotfiles).unwrap();
        let outcome = sync_grammar(
            &sh,
            &exts[0],
            "feruscad",
            &exts[0].grammars["feruscad"],
            None,
        )
        .unwrap();
        assert_eq!(outcome, GrammarSyncOutcome::MissingWasiSdk);

        // first compile checks out pinned rev and invokes clang with Zed's exact flags
        let outcome = sync_grammar(
            &sh,
            &exts[0],
            "feruscad",
            &exts[0].grammars["feruscad"],
            Some(&clang),
        )
        .unwrap();
        assert_eq!(outcome, GrammarSyncOutcome::Compiled);
        assert_eq!(
            fs::read_to_string(ext_dir.join("grammars/feruscad.wasm")).unwrap(),
            "wasm-bytes"
        );
        let logged = fs::read_to_string(&args_log).unwrap();
        assert!(logged.contains("-fPIC"));
        assert!(logged.contains("-shared"));
        assert!(logged.contains("-Os"));
        assert!(logged.contains("-Wl,--export=tree_sitter_feruscad"));
        assert!(logged.contains("-Wl,--max-memory=4294967296"));

        // second run with same rev skips compilation completely
        let failing_clang = write_stub_clang(&dir.path().join("fail"), &args_log, true);
        let outcome = sync_grammar(
            &sh,
            &exts[0],
            "feruscad",
            &exts[0].grammars["feruscad"],
            Some(&failing_clang),
        )
        .unwrap();
        assert_eq!(outcome, GrammarSyncOutcome::UpToDate);

        // bumping rev in extension.toml triggers checkout + recompile
        fs::write(
            upstream.join("editors/tree-sitter-feruscad/src/parser.c"),
            "int tree_sitter_feruscad(void) { return 2; }\n",
        )
        .unwrap();
        run_quiet(cmd!(sh, "git -C {upstream} add .")).unwrap();
        run_quiet(cmd!(sh, "git -C {upstream} commit -m v2")).unwrap();
        let rev2 = cmd!(sh, "git -C {upstream} rev-parse HEAD")
            .quiet()
            .read()
            .unwrap()
            .trim()
            .to_owned();
        write_manifest(&rev2);

        let exts = discover(&dotfiles).unwrap();
        let outcome = sync_grammar(
            &sh,
            &exts[0],
            "feruscad",
            &exts[0].grammars["feruscad"],
            Some(&clang),
        )
        .unwrap();
        assert_eq!(outcome, GrammarSyncOutcome::Compiled);
        let checked_out = cmd!(sh, "git -C {ext_dir}/grammars/feruscad rev-parse HEAD")
            .quiet()
            .read()
            .unwrap();
        assert_eq!(checked_out.trim(), rev2);
    }
}
