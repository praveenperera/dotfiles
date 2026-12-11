//! Excludes `~/code` and agent data directories from macOS Spotlight Search Privacy
//!
//! Coding agents churn thousands of files across repositories, worktrees, app-support
//! stores, caches, and logs, which keeps `mds_stores` and `mdworker_shared` busy
//! reindexing. Uses the same private CoreServices functions (`_MDCopyExclusionList`
//! and `_MDSetExclusion`) that System Settings calls so exclusions apply immediately
//! and persist across dotfiles runs

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use eyre::{bail, eyre, Result};

/// Home-relative directories excluded from macOS Spotlight indexing
///
/// Missing directories are skipped. Symlinks whose resolved target already sits under
/// an excluded directory (such as `~/.claude -> ~/code/dotfiles/claude`) are treated
/// as already covered
const EXCLUDED_HOME_DIRS: &[&str] = &[
    // repositories, worktrees, and build artifacts
    "code",
    "worktrees",
    "tmp-worktrees",
    "conductor",
    // Codex
    ".codex",
    ".cache/codex-runtimes",
    ".local/share/codex-voice",
    "Library/Application Support/Codex",
    "Library/Application Support/com.openai.codex",
    "Library/Caches/Codex",
    "Library/Caches/com.openai.codex",
    "Library/Logs/com.openai.codex",
    // T3 Code
    ".t3",
    "Library/Application Support/t3code",
    "Library/Application Support/t3code-v2",
    "Library/Caches/com.t3tools.t3code",
    "Library/Caches/com.t3tools.t3code.ShipIt",
    "Library/Caches/t3code-updater",
    "Library/Caches/dev.praveen.t3-desktop-sync",
    // Claude
    ".claude",
    ".cache/claude",
    ".local/share/claude",
    ".local/state/claude",
    "Library/Application Support/Claude",
    "Library/Caches/claude-cli-nodejs",
    "Library/Caches/com.anthropic.claudefordesktop",
    "Library/Caches/com.anthropic.claudefordesktop.ShipIt",
    "Library/Logs/Claude",
    // Antigravity (agy)
    ".gemini",
    ".antigravity",
    ".cache/antigravity",
    ".local/state/agy-import",
    "Library/Application Support/antigravity",
    "Library/Caches/antigravity",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnsureOutcome {
    Added,
    AlreadyExcluded,
    SkippedMissing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ResolvedTarget {
    Directory(PathBuf),
    SymlinkToDirectory(PathBuf),
    Missing,
}

trait ExclusionStore {
    fn exclusions(&self) -> Result<Vec<String>>;
    fn set_exclusion(&self, path: &str, excluded: bool) -> Result<()>;
}

/// Ensures `~/code` and agent directories are in the macOS Spotlight Search Privacy list
pub(super) fn ensure() -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use colored::Colorize;

        let home = crate::fsutil::home_dir()?;
        let store = match macos::CoreServicesStore::open() {
            Ok(store) => store,
            Err(error) => {
                println!(
                    "{} {error}",
                    "could not open Spotlight Search Privacy store; configure exclusions in System Settings > Spotlight > Search Privacy:"
                        .yellow()
                );
                return Ok(());
            }
        };

        let mut current = match store.exclusions() {
            Ok(list) => list,
            Err(error) => {
                println!(
                    "{} {error}",
                    "could not read Spotlight Search Privacy list:".yellow()
                );
                return Ok(());
            }
        };

        for relative in EXCLUDED_HOME_DIRS {
            let path = home.join(relative);
            match ensure_excluded_with_cache(&store, &mut current, &path) {
                Ok(EnsureOutcome::Added) => {
                    println!(
                        "{}",
                        format!("excluded {} from Spotlight", path.display()).green()
                    );
                }
                Ok(EnsureOutcome::AlreadyExcluded | EnsureOutcome::SkippedMissing) => {}
                Err(error) => {
                    println!(
                        "{} {error}",
                        format!("could not exclude {} from Spotlight:", path.display()).yellow()
                    );
                }
            }
        }
    }

    Ok(())
}

fn is_covered_by(candidate: &Path, exclusions: &[String]) -> bool {
    exclusions
        .iter()
        .any(|entry| candidate.starts_with(Path::new(entry)))
}

/// Resolves `path` to the canonical absolute directory path Spotlight stores
fn resolve_target(path: &Path) -> Result<ResolvedTarget> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(ResolvedTarget::Missing),
        Err(err) => return Err(err.into()),
    };

    if metadata.file_type().is_symlink() {
        let target_meta = match fs::metadata(path) {
            Ok(meta) => meta,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok(ResolvedTarget::Missing),
            Err(err) => return Err(err.into()),
        };
        if !target_meta.is_dir() {
            bail!("not a directory: {}", path.display());
        }
        return Ok(ResolvedTarget::SymlinkToDirectory(fs::canonicalize(path)?));
    }

    if !metadata.is_dir() {
        bail!("not a directory: {}", path.display());
    }

    Ok(ResolvedTarget::Directory(fs::canonicalize(path)?))
}

fn ensure_excluded_with_cache(
    store: &dyn ExclusionStore,
    current: &mut Vec<String>,
    path: &Path,
) -> Result<EnsureOutcome> {
    let canonical = match resolve_target(path)? {
        ResolvedTarget::Missing => return Ok(EnsureOutcome::SkippedMissing),
        ResolvedTarget::SymlinkToDirectory(target) => {
            if is_covered_by(&target, current) {
                return Ok(EnsureOutcome::AlreadyExcluded);
            }
            bail!("refusing symbolic link: {}", path.display());
        }
        ResolvedTarget::Directory(canonical) => canonical,
    };

    if is_covered_by(&canonical, current) {
        return Ok(EnsureOutcome::AlreadyExcluded);
    }

    let canonical_str = canonical
        .to_str()
        .ok_or_else(|| eyre!("path is not valid UTF-8: {}", canonical.display()))?;

    store.set_exclusion(canonical_str, true)?;

    let after = store.exclusions()?;
    if !after.iter().any(|entry| entry == canonical_str) {
        bail!("Spotlight readback did not include {canonical_str}");
    }

    let remaining: HashSet<&str> = after.iter().map(String::as_str).collect();
    let dropped: Vec<&str> = current
        .iter()
        .map(String::as_str)
        .filter(|entry| !remaining.contains(entry))
        .collect();
    if !dropped.is_empty() {
        bail!(
            "Spotlight dropped unrelated exclusion entries while adding {canonical_str}: {}",
            dropped.join(", ")
        );
    }

    *current = after;
    Ok(EnsureOutcome::Added)
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::{c_char, c_void, CStr};
    use std::ptr;
    use std::thread;
    use std::time::Duration;

    use eyre::{bail, eyre, Result};

    use super::ExclusionStore;

    type CFTypeRef = *const c_void;
    type CFArrayRef = *const c_void;
    type CFStringRef = *const c_void;
    type CFIndex = isize;
    type CFTypeID = usize;

    type CopyExclusionListFn = unsafe extern "C" fn() -> CFTypeRef;
    type SetExclusionFn = unsafe extern "C" fn(CFStringRef, u8) -> i32;

    const CORESERVICES_PATH: &CStr =
        c"/System/Library/Frameworks/CoreServices.framework/CoreServices";
    const COPY_EXCLUSION_LIST_SYM: &CStr = c"_MDCopyExclusionList";
    const SET_EXCLUSION_SYM: &CStr = c"_MDSetExclusion";
    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
    const READ_ATTEMPTS: u64 = 3;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: CFTypeRef);
        fn CFGetTypeID(cf: CFTypeRef) -> CFTypeID;
        fn CFArrayGetTypeID() -> CFTypeID;
        fn CFArrayGetCount(array: CFArrayRef) -> CFIndex;
        fn CFArrayGetValueAtIndex(array: CFArrayRef, idx: CFIndex) -> CFTypeRef;
        fn CFStringGetTypeID() -> CFTypeID;
        fn CFStringCreateWithBytes(
            alloc: CFTypeRef,
            bytes: *const u8,
            num_bytes: CFIndex,
            encoding: u32,
            is_external_representation: u8,
        ) -> CFStringRef;
        fn CFStringGetLength(string: CFStringRef) -> CFIndex;
        fn CFStringGetMaximumSizeForEncoding(length: CFIndex, encoding: u32) -> CFIndex;
        fn CFStringGetCString(
            string: CFStringRef,
            buffer: *mut c_char,
            buffer_size: CFIndex,
            encoding: u32,
        ) -> u8;
    }

    struct CfOwned(CFTypeRef);

    impl Drop for CfOwned {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CFRelease(self.0) };
            }
        }
    }

    pub(super) struct CoreServicesStore {
        copy_exclusion_list: CopyExclusionListFn,
        set_exclusion: SetExclusionFn,
    }

    impl CoreServicesStore {
        pub(super) fn open() -> Result<Self> {
            // handle stays open for the life of the process so function pointers remain valid
            let handle = unsafe { libc::dlopen(CORESERVICES_PATH.as_ptr(), libc::RTLD_NOW) };
            if handle.is_null() {
                let reason = unsafe {
                    let err = libc::dlerror();
                    if err.is_null() {
                        "unknown error".to_owned()
                    } else {
                        CStr::from_ptr(err).to_string_lossy().into_owned()
                    }
                };
                bail!(
                    "cannot load {}: {reason}",
                    CORESERVICES_PATH.to_string_lossy()
                );
            }

            let copy_ptr = unsafe { libc::dlsym(handle, COPY_EXCLUSION_LIST_SYM.as_ptr()) };
            if copy_ptr.is_null() {
                bail!("_MDCopyExclusionList is not available in CoreServices");
            }

            let set_ptr = unsafe { libc::dlsym(handle, SET_EXCLUSION_SYM.as_ptr()) };
            if set_ptr.is_null() {
                bail!("_MDSetExclusion is not available in CoreServices");
            }

            let copy_exclusion_list: CopyExclusionListFn = unsafe { std::mem::transmute(copy_ptr) };
            let set_exclusion: SetExclusionFn = unsafe { std::mem::transmute(set_ptr) };

            Ok(Self {
                copy_exclusion_list,
                set_exclusion,
            })
        }
    }

    impl ExclusionStore for CoreServicesStore {
        fn exclusions(&self) -> Result<Vec<String>> {
            let mut list_ptr = ptr::null();
            for attempt in 1..=READ_ATTEMPTS {
                list_ptr = unsafe { (self.copy_exclusion_list)() };
                if !list_ptr.is_null() {
                    break;
                }
                if attempt < READ_ATTEMPTS {
                    thread::sleep(Duration::from_millis(100 * attempt));
                }
            }

            if list_ptr.is_null() {
                bail!("_MDCopyExclusionList returned NULL after {READ_ATTEMPTS} attempts");
            }

            let list = CfOwned(list_ptr);
            let array_type = unsafe { CFArrayGetTypeID() };
            if unsafe { CFGetTypeID(list.0) } != array_type {
                bail!("_MDCopyExclusionList did not return a CFArray");
            }

            let count = unsafe { CFArrayGetCount(list.0) };
            let string_type = unsafe { CFStringGetTypeID() };
            let mut paths = Vec::with_capacity(usize::try_from(count).unwrap_or(0));

            for idx in 0..count {
                let item = unsafe { CFArrayGetValueAtIndex(list.0, idx) };
                if item.is_null() || unsafe { CFGetTypeID(item) } != string_type {
                    bail!("_MDCopyExclusionList returned a non-string entry");
                }
                paths.push(cf_string_to_rust(item)?);
            }

            Ok(paths)
        }

        fn set_exclusion(&self, path: &str, excluded: bool) -> Result<()> {
            let num_bytes = CFIndex::try_from(path.len())
                .map_err(|_| eyre!("path length exceeds CFIndex: {path}"))?;
            let cf_str = unsafe {
                CFStringCreateWithBytes(
                    ptr::null(),
                    path.as_ptr(),
                    num_bytes,
                    K_CF_STRING_ENCODING_UTF8,
                    0,
                )
            };
            if cf_str.is_null() {
                bail!("failed to allocate CFString for {path}");
            }

            let _owned = CfOwned(cf_str);
            let status = unsafe { (self.set_exclusion)(cf_str, u8::from(excluded)) };
            if status != 0 {
                bail!("_MDSetExclusion({path}, {excluded}) failed with status {status}");
            }

            Ok(())
        }
    }

    fn cf_string_to_rust(cf_str: CFStringRef) -> Result<String> {
        let len = unsafe { CFStringGetLength(cf_str) };
        let max_size = unsafe { CFStringGetMaximumSizeForEncoding(len, K_CF_STRING_ENCODING_UTF8) }
            .checked_add(1)
            .ok_or_else(|| eyre!("CFString buffer size overflow"))?;
        let buf_len =
            usize::try_from(max_size).map_err(|_| eyre!("negative CFString buffer size"))?;

        let mut buf = vec![0u8; buf_len];
        let ok = unsafe {
            CFStringGetCString(
                cf_str,
                buf.as_mut_ptr().cast::<c_char>(),
                max_size,
                K_CF_STRING_ENCODING_UTF8,
            )
        };
        if ok == 0 {
            bail!("CFStringGetCString failed to convert exclusion path to UTF-8");
        }

        let c_str = CStr::from_bytes_until_nul(&buf)
            .map_err(|_| eyre!("CFStringGetCString did not NUL-terminate buffer"))?;
        Ok(c_str.to_str()?.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;
    use std::os::unix::fs::symlink;

    use eyre::Result;
    use tempfile::tempdir;

    use super::{ensure_excluded_with_cache, EnsureOutcome, ExclusionStore};

    struct FakeStore {
        entries: RefCell<Vec<String>>,
        set_calls: RefCell<Vec<(String, bool)>>,
        drop_existing_on_add: bool,
        ignore_set: bool,
    }

    impl FakeStore {
        fn new(entries: &[&str]) -> Self {
            Self {
                entries: RefCell::new(entries.iter().map(|s| (*s).to_owned()).collect()),
                set_calls: RefCell::new(Vec::new()),
                drop_existing_on_add: false,
                ignore_set: false,
            }
        }
    }

    impl ExclusionStore for FakeStore {
        fn exclusions(&self) -> Result<Vec<String>> {
            Ok(self.entries.borrow().clone())
        }

        fn set_exclusion(&self, path: &str, excluded: bool) -> Result<()> {
            self.set_calls
                .borrow_mut()
                .push((path.to_owned(), excluded));
            if self.ignore_set {
                return Ok(());
            }

            let mut entries = self.entries.borrow_mut();
            if self.drop_existing_on_add {
                entries.clear();
            }
            if excluded {
                if !entries.iter().any(|entry| entry == path) {
                    entries.push(path.to_owned());
                }
            } else {
                entries.retain(|entry| entry != path);
            }
            Ok(())
        }
    }

    #[test]
    fn adds_missing_exclusion_and_is_idempotent() {
        let dir = tempdir().unwrap();
        let code = dir.path().join("code");
        fs::create_dir(&code).unwrap();
        let canonical = fs::canonicalize(&code).unwrap();

        let store = FakeStore::new(&["/existing/path"]);
        let mut current = store.exclusions().unwrap();

        let first = ensure_excluded_with_cache(&store, &mut current, &code).unwrap();
        let second = ensure_excluded_with_cache(&store, &mut current, &code).unwrap();

        assert_eq!(first, EnsureOutcome::Added);
        assert_eq!(second, EnsureOutcome::AlreadyExcluded);
        assert_eq!(
            store.exclusions().unwrap(),
            vec![
                "/existing/path".to_owned(),
                canonical.to_string_lossy().into_owned(),
            ]
        );
        assert_eq!(store.set_calls.borrow().len(), 1);
    }

    #[test]
    fn treats_symlink_into_excluded_dir_as_covered() {
        let dir = tempdir().unwrap();
        let code = dir.path().join("code");
        let dotfiles_claude = code.join("dotfiles/claude");
        let dot_claude = dir.path().join(".claude");
        fs::create_dir_all(&dotfiles_claude).unwrap();
        symlink(&dotfiles_claude, &dot_claude).unwrap();

        let store = FakeStore::new(&[]);
        let mut current = store.exclusions().unwrap();

        assert_eq!(
            ensure_excluded_with_cache(&store, &mut current, &code).unwrap(),
            EnsureOutcome::Added
        );
        assert_eq!(
            ensure_excluded_with_cache(&store, &mut current, &dot_claude).unwrap(),
            EnsureOutcome::AlreadyExcluded
        );
        assert_eq!(store.set_calls.borrow().len(), 1);
    }

    #[test]
    fn skips_nonexistent_directory() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("code");
        let store = FakeStore::new(&[]);
        let mut current = store.exclusions().unwrap();

        let outcome = ensure_excluded_with_cache(&store, &mut current, &missing).unwrap();

        assert_eq!(outcome, EnsureOutcome::SkippedMissing);
        assert!(store.set_calls.borrow().is_empty());
    }

    #[test]
    fn rejects_uncovered_symlink_and_regular_file() {
        let dir = tempdir().unwrap();
        let real = dir.path().join("real");
        let link = dir.path().join("code");
        let file = dir.path().join("file");
        fs::create_dir(&real).unwrap();
        symlink(&real, &link).unwrap();
        fs::write(&file, "not a dir").unwrap();

        let store = FakeStore::new(&[]);
        let mut current = store.exclusions().unwrap();

        assert!(ensure_excluded_with_cache(&store, &mut current, &link).is_err());
        assert!(ensure_excluded_with_cache(&store, &mut current, &file).is_err());
        assert!(store.set_calls.borrow().is_empty());
    }

    #[test]
    fn fails_if_readback_misses_path_or_drops_unrelated_entries() {
        let dir = tempdir().unwrap();
        let code = dir.path().join("code");
        fs::create_dir(&code).unwrap();

        let mut ignored = FakeStore::new(&["/keep"]);
        ignored.ignore_set = true;
        let mut current = ignored.exclusions().unwrap();
        assert!(ensure_excluded_with_cache(&ignored, &mut current, &code).is_err());

        let mut dropped = FakeStore::new(&["/keep"]);
        dropped.drop_existing_on_add = true;
        let mut current = dropped.exclusions().unwrap();
        assert!(ensure_excluded_with_cache(&dropped, &mut current, &code).is_err());
    }
}
