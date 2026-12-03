// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file written whole: to a file of its own beside it, then renamed over
//! it, so that a reader finds the old whole or the new whole. No `fsync`:
//! a file that a crash cut short fails its seal, and is read as nothing.
//! The folders that it makes are the user's alone, and the cache's folder,
//! where a run makes it, holds the tag that marks it as a cache.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{ErrorKind, Write as _};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::folder::{TAG, TAGGED};

/// The number of the next file written in this process, which, with the
/// process's own, names the file that is renamed into place.
static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Writes `bytes` whole as the file at `place`, making the folders above
/// it.
///
/// # Errors
///
/// Why it was not written, naming the file, where a folder could not be
/// made or the file could not be written or renamed into place; nothing
/// of it is left behind.
pub(super) fn whole(place: &Path, bytes: &[u8]) -> Result<(), String> {
    let said = |error: std::io::Error| format!("{}: {error}", place.display());
    let (Some(folder), Some(name)) = (place.parent(), place.file_name()) else {
        return Err(format!("{}: no folder holds it", place.display()));
    };
    builder().recursive(true).create(folder).map_err(said)?;
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut beside = name.to_os_string();
    beside.push(format!(".{}.{number}.new", std::process::id()));
    let beside = folder.join(beside);
    let written = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&beside)
        .and_then(|mut file| file.write_all(bytes))
        .and_then(|()| fs::rename(&beside, place));
    if written.is_err() {
        let _ = fs::remove_file(&beside);
    }
    written.map_err(said)
}

/// Makes the cache's folder `root` where it does not stand, with the
/// folders above it, and writes the tag into it where this run made it:
/// a folder that stands already is the user's, and is not marked.
///
/// # Errors
///
/// Why it was not made, naming the folder.
pub(super) fn made(root: &Path) -> Result<(), String> {
    if fs::symlink_metadata(root).is_ok() {
        return Ok(());
    }
    let said = |error: std::io::Error| format!("{}: {error}", root.display());
    if let Some(above) = root.parent() {
        DirBuilder::new()
            .recursive(true)
            .create(above)
            .map_err(said)?;
    }
    match builder().create(root) {
        Ok(()) => whole(&root.join(TAG), TAGGED.as_bytes()),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(said(error)),
    }
}

/// Returns what makes a folder that only the user may read or write.
fn builder() -> DirBuilder {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        let mut builder = DirBuilder::new();
        builder.mode(0o700);
        builder
    }
    #[cfg(not(unix))]
    {
        DirBuilder::new()
    }
}
