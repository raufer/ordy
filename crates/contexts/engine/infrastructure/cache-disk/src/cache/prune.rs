// SPDX-License-Identifier: MIT OR Apache-2.0
//! The prune: once a day at most, what no run has written or refreshed for
//! 30 days is removed, and so is a file that a write left behind, and a
//! folder that is left empty. A folder of another codec's major or
//! extractor goes once its newest pack is that old. What cannot be
//! removed stays, and the next prune tries again.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime};

use super::folder::{NEWEST, PACK, PRUNED};
use super::written::whole;

/// A day.
pub(super) const DAY: Duration = Duration::from_hours(24);

/// How long a pack is kept that no run wrote or refreshed.
const KEPT: Duration = Duration::from_hours(30 * 24);

/// Returns when the file at `place` was last changed, where it can be read.
fn changed(place: &Path) -> Option<SystemTime> {
    fs::symlink_metadata(place)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// Prunes the cache's folder `root`, for a run that began at `begun`,
/// unless it was pruned less than a day before.
pub(super) fn pruned(root: &Path, begun: SystemTime) {
    let last = root.join(PRUNED);
    if changed(&last).is_some_and(|when| when + DAY > begun) || whole(&last, b"").is_err() {
        return;
    }
    let _ = fs::File::options()
        .write(true)
        .open(&last)
        .and_then(|file| file.set_modified(begun));
    let Ok(majors) = fs::read_dir(root.join("facts")) else {
        return;
    };
    for major in majors.flatten().map(|entry| entry.path()) {
        if let Ok(repositories) = fs::read_dir(&major) {
            repositories
                .flatten()
                .for_each(|repository| repository_pruned(&repository.path(), begun));
        }
        let _ = fs::remove_dir(&major);
    }
}

/// Prunes the folder `folder` of one repository: each pack and each file
/// left behind that is older than 30 days, the name of its newest where
/// that pack is gone, and the folder itself where it is left empty.
fn repository_pruned(folder: &Path, begun: SystemTime) {
    let Ok(files) = fs::read_dir(folder) else {
        return;
    };
    for place in files.flatten().map(|entry| entry.path()) {
        let name = place
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let stale = changed(&place).is_some_and(|when| when + KEPT < begun);
        if stale && name != NEWEST {
            let _ = fs::remove_file(&place);
        }
    }
    let newest = fs::read_to_string(folder.join(NEWEST)).unwrap_or_default();
    if !folder.join(format!("{newest}{PACK}")).exists() {
        let _ = fs::remove_file(folder.join(NEWEST));
    }
    let _ = fs::remove_dir(folder);
}
