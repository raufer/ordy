// SPDX-License-Identifier: MIT OR Apache-2.0
//! What prepares a folder on disk for a test: the folder itself, with the
//! home of the user that the test stands for, and the files, the links and
//! the nested trees that a prepared tree says.
//!
//! Nothing here starts a program. What makes a folder another tree, and
//! what makes a folder the place that an adapter reads, are the adapter's
//! own to say: its tests make them, and hand over what makes a nested
//! tree.

use std::path::{Path, PathBuf};

use super::prepared::{Placed, Prepared};

/// The reason that each function here gives for a panic.
const WHY: &str = "what prepares a test fails as an assertion does";

/// Holds a folder made for one test and, beside it, the home of the user
/// that the test stands for; both are removed when the value is dropped.
#[derive(Debug)]
pub struct Folder {
    /// Where the folder stands.
    path: PathBuf,
    /// Where the user's home stands: the folder's name, and `.home`.
    home: PathBuf,
}

impl Folder {
    /// Returns a folder named `name` under `parent`, with a home beside
    /// it, both made empty: what a run left behind is removed first.
    ///
    /// # Panics
    ///
    /// Where a folder cannot be removed or made.
    #[expect(
        clippy::expect_used,
        reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
    )]
    #[must_use]
    pub fn fresh(parent: &Path, name: &str) -> Self {
        let made = Self {
            path: parent.join(name),
            home: parent.join(format!("{name}.home")),
        };
        for folder in [&made.path, &made.home] {
            if folder.exists() {
                std::fs::remove_dir_all(folder).expect(WHY);
            }
            std::fs::create_dir_all(folder).expect(WHY);
        }
        made
    }

    /// Returns where the folder stands.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns where the home of the test's user stands, which holds
    /// nothing until the test writes to it.
    #[must_use]
    pub fn home(&self) -> &Path {
        &self.home
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        // A folder that cannot be removed is left for the next run, which
        // removes it before it makes its own.
        let _ = std::fs::remove_dir_all(&self.path);
        let _ = std::fs::remove_dir_all(&self.home);
    }
}

/// Returns the path on disk that `bytes`, a path of a tree, name under
/// `folder`.
///
/// # Panics
///
/// Where the bytes are not UTF-8 on a system whose names are text.
#[must_use]
pub fn on_disk(folder: &Path, bytes: &[u8]) -> PathBuf {
    folder.join(named(bytes))
}

/// Returns the name on disk that `bytes` spell, which on Unix are a name
/// whatever they are.
#[cfg(unix)]
fn named(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt as _;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

/// Returns the name on disk that `bytes` spell, which are text.
#[cfg(not(unix))]
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn named(bytes: &[u8]) -> PathBuf {
    PathBuf::from(std::str::from_utf8(bytes).expect(WHY))
}

/// Makes `folder` hold exactly what `prepared` says: everything that
/// stands there is removed first, then each file, each link and each
/// nested tree is made, as [`add`] makes them.
///
/// # Panics
///
/// Where the folder cannot be read or written, and as [`add`].
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub fn write(prepared: &Prepared, folder: &Path, nested: &dyn Fn(&Path)) {
    for entry in std::fs::read_dir(folder).expect(WHY) {
        let entry = entry.expect(WHY);
        if entry.file_type().expect(WHY).is_dir() {
            std::fs::remove_dir_all(entry.path()).expect(WHY);
        } else {
            std::fs::remove_file(entry.path()).expect(WHY);
        }
    }
    add(prepared, folder, nested);
}

/// Makes each file, each link and each nested tree of `prepared` under
/// `folder`, beside whatever stands there. For a nested tree the folder is
/// made, and `nested` is called with it: the caller, an adapter's test,
/// makes it another tree in the adapter's own way.
///
/// # Panics
///
/// Where the folder cannot be written, as `nested` panics, and for a link
/// on a system that this function makes no link on.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
pub fn add(prepared: &Prepared, folder: &Path, nested: &dyn Fn(&Path)) {
    for (bytes, placed) in prepared.placed() {
        let place = on_disk(folder, bytes);
        if let Some(parent) = place.parent() {
            std::fs::create_dir_all(parent).expect(WHY);
        }
        match placed {
            Placed::File(content) => std::fs::write(&place, content).expect(WHY),
            Placed::Link(target) => link(&named(target), &place),
            Placed::Nested => {
                std::fs::create_dir_all(&place).expect(WHY);
                nested(&place);
            }
        }
    }
}

/// Makes a symbolic link at `place` to `target`.
#[cfg(unix)]
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn link(target: &Path, place: &Path) {
    std::os::unix::fs::symlink(target, place).expect(WHY);
}

/// Makes no link: the tests that prepare one run on Unix alone.
#[cfg(not(unix))]
#[expect(
    clippy::panic,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn link(_target: &Path, place: &Path) {
    panic!("no link is made at {} on this system", place.display());
}
