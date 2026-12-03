// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file of the cache opened with care: without waiting, held to be a
//! regular file by its handle, and read up to its length and a bound, so
//! that a pipe, a device or a link to one that stands where a file of the
//! cache should is read as nothing, and no file is read past what the
//! cache writes.

use std::fs::{File, OpenOptions};
use std::io::Read as _;
use std::path::Path;

/// Returns the bytes of the regular file at `place`, links followed, where
/// it holds at most `most` bytes: none where it is no regular file, holds
/// more, or cannot be read.
pub(super) fn bounded(place: &Path, most: u64) -> Option<Vec<u8>> {
    let file = readable(place)?;
    let length = file.metadata().ok()?.len();
    if length > most {
        return None;
    }
    let mut bytes = Vec::with_capacity(usize::try_from(length).ok()?);
    file.take(length).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Returns the regular file at `place`, links followed, opened to read:
/// none where it is no regular file or cannot be opened.
pub(super) fn readable(place: &Path) -> Option<File> {
    let mut options = OpenOptions::new();
    options.read(true);
    opened(place, options)
}

/// Returns the regular file at `place`, links followed, opened to write:
/// none where it is no regular file or cannot be opened.
pub(super) fn writable(place: &Path) -> Option<File> {
    let mut options = OpenOptions::new();
    options.write(true);
    opened(place, options)
}

/// Returns the regular file at `place` opened with `options`, without
/// waiting for a pipe's other end.
fn opened(place: &Path, options: OpenOptions) -> Option<File> {
    #[cfg(unix)]
    let options = {
        use std::os::unix::fs::OpenOptionsExt as _;
        let mut options = options;
        let waiting = rustix::fs::OFlags::NONBLOCK.bits();
        options.custom_flags(i32::try_from(waiting).unwrap_or_default());
        options
    };
    let file = options.open(place).ok()?;
    file.metadata().ok()?.is_file().then_some(file)
}
