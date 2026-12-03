// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where the cache's folder stands, by the variables that a host reads,
//! and what stands in it: the tag that marks it as a cache, and a folder
//! for each codec's major and extractor, which holds a folder for each
//! repository, which holds a pack for each of its trees and the name of
//! its newest.

use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use facts::{Extractor, VERSION};
use sha2::{Digest, Sha256};

/// The name of the file that marks the folder as a cache, which backups
/// and archivers pass over.
pub(super) const TAG: &str = "CACHEDIR.TAG";

/// What the tag holds: the signature that marks a cache, and what made it.
pub(super) const TAGGED: &str = "Signature: 8a477f597d28d172789f06886806bc55\n\
# This file is a cache directory tag created by ordy.\n\
# For information about cache directory tags, see https://bford.info/cachedir/\n";

/// The name of the file, in a repository's folder, that names its newest
/// tree's pack.
pub(super) const NEWEST: &str = "newest";

/// The ending of a pack's name.
pub(super) const PACK: &str = ".pack";

/// The name of the file whose time says when the folder was last pruned.
pub(super) const PRUNED: &str = "last-pruned";

/// Names the system whose rules place the cache's folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    /// macOS: `~/Library/Caches/ordy`.
    MacOs,
    /// Windows: `%LOCALAPPDATA%\ordy\cache`.
    Windows,
    /// Any other: `~/.cache/ordy`.
    Other,
}

impl System {
    /// The system that this program was built for.
    pub const THIS: Self = if cfg!(target_os = "macos") {
        Self::MacOs
    } else if cfg!(windows) {
        Self::Windows
    } else {
        Self::Other
    };
}

/// Holds the variables that place the cache's folder, as a host reads
/// them: none where one is not set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Variables {
    /// `ORDY_CACHE_DIR`: the folder itself.
    pub cache_dir: Option<OsString>,
    /// `XDG_CACHE_HOME`: the folder of a user's caches, on a system other
    /// than Windows.
    pub xdg_cache_home: Option<OsString>,
    /// `LOCALAPPDATA`: the folder of a user's own data, on Windows.
    pub local_app_data: Option<OsString>,
    /// The user's home folder.
    pub home: Option<PathBuf>,
}

/// Returns the cache's folder on `system`, by `variables`: `cache_dir`
/// where it is set and not empty; else, on a system other than Windows,
/// `ordy` in `xdg_cache_home` where it is an absolute path; else the
/// system's own place under the user's folders. None where none of these
/// is known, and then nothing is kept.
///
/// # Examples
///
/// ```
/// use std::path::PathBuf;
///
/// use ordy_cache_disk::{System, Variables, folder};
///
/// let home = Variables { home: Some(PathBuf::from("/home/one")), ..Variables::default() };
/// assert_eq!(folder(&home, System::Other), Some(PathBuf::from("/home/one/.cache/ordy")));
/// ```
#[must_use]
pub fn folder(variables: &Variables, system: System) -> Option<PathBuf> {
    let set = |value: &Option<OsString>| value.clone().filter(|value| !value.is_empty());
    if let Some(asked) = set(&variables.cache_dir) {
        return Some(PathBuf::from(asked));
    }
    let xdg = set(&variables.xdg_cache_home).map(PathBuf::from);
    match (system, xdg) {
        (System::MacOs | System::Other, Some(xdg)) if xdg.is_absolute() => Some(xdg.join("ordy")),
        (System::MacOs, _) => Some(variables.home.as_ref()?.join("Library/Caches/ordy")),
        (System::Other, _) => Some(variables.home.as_ref()?.join(".cache/ordy")),
        (System::Windows, _) => Some(
            PathBuf::from(set(&variables.local_app_data)?)
                .join("ordy")
                .join("cache"),
        ),
    }
}

/// Returns the folder under `root` of the facts that `extractor` reads, in
/// the codec's major of this build.
pub(super) fn of_facts(root: &Path, extractor: Extractor) -> PathBuf {
    root.join("facts")
        .join(format!("v{}-e{}", VERSION.major, extractor.number()))
}

/// Returns the name that stands for the folder `place`: 32 hexadecimal
/// digits of the SHA-256 of its path's bytes.
pub(super) fn named(place: &Path) -> String {
    let digest = Sha256::digest(place.as_os_str().as_encoded_bytes());
    digest
        .iter()
        .take(16)
        .fold(String::new(), |mut name, byte| {
            let _ = write!(name, "{byte:02x}");
            name
        })
}
