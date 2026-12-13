//! Keeps one project file open in one window only.
//!
//! A window that opens (or saves to) a project file takes an exclusive operating-system lock on
//! a small file in the settings folder (`NapkinUML/locks/<hash>.lock`), named after the project's
//! full path. Another window, which is another process, then fails to take the same lock and
//! refuses to open the file. The lock goes when the window closes the project or ends, and the
//! operating system drops it as well when the program crashes, so no stale lock stays behind.
//!
//! The project file itself is not locked: on Windows that would also stop this window from
//! writing it, and no lock file appears beside the person's projects.

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

/// The lock a window holds on one project file while it has that file open.
pub struct FileLock {
    /// Kept open: closing the handle releases the lock.
    _file: File,
    /// The project file's full path, written the same way for every window (see `key`).
    key: String,
}

pub enum LockError {
    /// Another window has this project file open.
    Held,
}

impl FileLock {
    /// Whether this lock is the one for `path`.
    pub fn is_for(&self, path: &Path) -> bool {
        key(path) == self.key
    }
}

/// Take the lock for the project file `path` (it need not exist yet).
///
/// `Ok(None)` means no lock could be made (no settings folder, a read-only disk, ...): the file
/// opens anyway, as it did before there were locks, rather than not at all.
pub fn acquire(path: &Path) -> Result<Option<FileLock>, LockError> {
    if crate::settings::READ_ONLY.load(std::sync::atomic::Ordering::Relaxed) {
        // a --screenshot check leaves no trace and never stands in a person's way
        return Ok(None);
    }
    let Some(dir) = crate::settings::app_dir().map(|d| d.join("locks")) else { return Ok(None) };
    if std::fs::create_dir_all(&dir).is_err() {
        return Ok(None);
    }
    let key = key(path);
    let Ok(file) = OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(format!("{:016x}.lock", fnv1a(&key)))) else { return Ok(None) };
    match file.try_lock() {
        Ok(()) => Ok(Some(FileLock { _file: file, key })),
        Err(TryLockError::WouldBlock) => Err(LockError::Held),
        Err(TryLockError::Error(_)) => Ok(None),
    }
}

/// Whether another window has the project file `path` open (this window's own lock aside).
pub fn held_elsewhere(path: &Path) -> bool {
    matches!(acquire(path), Err(LockError::Held))
}

/// The full path of `path`, written the same way whichever window or relative path it came
/// from. The folder is resolved, not the file, which may not exist yet (Save As). Windows and
/// macOS file names ignore case, so case is ignored there too.
fn key(path: &Path) -> String {
    let abs = match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => {
            let parent = if parent.as_os_str().is_empty() { Path::new(".") } else { parent };
            std::fs::canonicalize(parent).map(|p| p.join(name)).unwrap_or_else(|_| path.to_path_buf())
        }
        _ => PathBuf::from(path),
    };
    let s = abs.to_string_lossy().into_owned();
    if cfg!(any(target_os = "windows", target_os = "macos")) {
        s.to_lowercase()
    } else {
        s
    }
}

/// FNV-1a: the same lock file name in every build of the program (std's hasher may change
/// between Rust versions, and then an old and a new window would not see each other's locks).
fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_lock_on_same_file_is_refused_until_the_first_goes() {
        let dir = std::env::temp_dir().join(format!("napkinuml-lock-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let lock_path = dir.join("x.lock");
        let a = OpenOptions::new().create(true).truncate(false).write(true).open(&lock_path).unwrap();
        a.try_lock().unwrap();
        let b = OpenOptions::new().create(true).truncate(false).write(true).open(&lock_path).unwrap();
        assert!(matches!(b.try_lock(), Err(TryLockError::WouldBlock)));
        drop(a);
        assert!(b.try_lock().is_ok());
        drop(b);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn key_is_the_same_for_relative_and_full_paths() {
        let cwd = std::env::current_dir().unwrap();
        assert_eq!(key(Path::new("some.umlp")), key(&cwd.join("some.umlp")));
        assert_eq!(key(Path::new("./some.umlp")), key(&cwd.join("some.umlp")));
    }
}
