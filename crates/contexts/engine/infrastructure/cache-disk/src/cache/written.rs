// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file written whole: to a file of its own beside it, then renamed over
//! it, so that a reader finds the old whole or the new whole. No `fsync`:
//! a file that a crash cut short fails its seal, and is read as nothing.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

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
    fs::create_dir_all(folder).map_err(said)?;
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
