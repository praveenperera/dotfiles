//! Excludes `~/code` from macOS Spotlight Search Privacy
//!
//! Coding agents churn thousands of files under `~/code` (builds, dependencies, worktrees),
//! which keeps `mds_stores` and `mdworker_shared` busy reindexing. Uses the same private
//! CoreServices functions (`_MDCopyExclusionList` and `_MDSetExclusion`) that System Settings
//! calls so the exclusion applies immediately and persists across dotfiles runs

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use eyre::{bail, eyre, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EnsureOutcome {
    Added,
    AlreadyExcluded,
    SkippedMissing,
}

trait ExclusionStore {
    fn exclusions(&self) -> Result<Vec<String>>;
    fn set_exclusion(&self, path: &str, excluded: bool) -> Result<()>;
}

/// Ensures `~/code` is in the macOS Spotlight Search Privacy list
pub(super) fn ensure() -> Result<()> {
    #[cfg(target_os = "macos")]
    {
        use colored::Colorize;

        let code_dir = crate::fsutil::home_dir()?.join("code");
        match macos::CoreServicesStore::open().and_then(|store| ensure_excluded(&store, &code_dir))
        {
            Ok(EnsureOutcome::Added) => {
                println!(
                    "{}",
                    format!("excluded {} from Spotlight", code_dir.display()).green()
                );
            }
            Ok(EnsureOutcome::AlreadyExcluded | EnsureOutcome::SkippedMissing) => {}
            Err(error) => {
                println!(
                    "{} {error}",
                    "could not exclude ~/code from Spotlight; add it in System Settings > Spotlight > Search Privacy:"
                        .yellow()
                );
            }
        }
    }

    Ok(())
}

/// Resolves `path` to the canonical absolute directory path Spotlight stores
fn resolve_directory(path: &Path) -> Result<Option<String>> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };

    if metadata.file_type().is_symlink() {
        bail!("refusing symbolic link: {}", path.display());
    }

    if !metadata.is_dir() {
        bail!("not a directory: {}", path.display());
    }

    let canonical = fs::canonicalize(path)?;
    let path_str = canonical
        .to_str()
        .ok_or_else(|| eyre!("path is not valid UTF-8: {}", canonical.display()))?;

    Ok(Some(path_str.to_owned()))
}

fn ensure_excluded(store: &dyn ExclusionStore, path: &Path) -> Result<EnsureOutcome> {
    let Some(canonical) = resolve_directory(path)? else {
        return Ok(EnsureOutcome::SkippedMissing);
    };

    let before = store.exclusions()?;
    if before.iter().any(|entry| entry == &canonical) {
        return Ok(EnsureOutcome::AlreadyExcluded);
    }

    store.set_exclusion(&canonical, true)?;

    let after = store.exclusions()?;
    if !after.iter().any(|entry| entry == &canonical) {
        bail!("Spotlight readback did not include {canonical}");
    }

    let remaining: HashSet<&str> = after.iter().map(String::as_str).collect();
    let dropped: Vec<&str> = before
        .iter()
        .map(String::as_str)
        .filter(|entry| !remaining.contains(entry))
        .collect();
    if !dropped.is_empty() {
        bail!(
            "Spotlight dropped unrelated exclusion entries while adding {canonical}: {}",
            dropped.join(", ")
        );
    }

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

    use super::{ensure_excluded, EnsureOutcome, ExclusionStore};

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

        let first = ensure_excluded(&store, &code).unwrap();
        let second = ensure_excluded(&store, &code).unwrap();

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
    fn skips_nonexistent_directory() {
        let dir = tempdir().unwrap();
        let missing = dir.path().join("code");
        let store = FakeStore::new(&[]);

        let outcome = ensure_excluded(&store, &missing).unwrap();

        assert_eq!(outcome, EnsureOutcome::SkippedMissing);
        assert!(store.set_calls.borrow().is_empty());
    }

    #[test]
    fn rejects_symlink_and_regular_file() {
        let dir = tempdir().unwrap();
        let real = dir.path().join("real");
        let link = dir.path().join("code");
        let file = dir.path().join("file");
        fs::create_dir(&real).unwrap();
        symlink(&real, &link).unwrap();
        fs::write(&file, "not a dir").unwrap();

        let store = FakeStore::new(&[]);

        assert!(ensure_excluded(&store, &link).is_err());
        assert!(ensure_excluded(&store, &file).is_err());
        assert!(store.set_calls.borrow().is_empty());
    }

    #[test]
    fn fails_if_readback_misses_path_or_drops_unrelated_entries() {
        let dir = tempdir().unwrap();
        let code = dir.path().join("code");
        fs::create_dir(&code).unwrap();

        let mut ignored = FakeStore::new(&["/keep"]);
        ignored.ignore_set = true;
        assert!(ensure_excluded(&ignored, &code).is_err());

        let mut dropped = FakeStore::new(&["/keep"]);
        dropped.drop_existing_on_add = true;
        assert!(ensure_excluded(&dropped, &code).is_err());
    }
}
