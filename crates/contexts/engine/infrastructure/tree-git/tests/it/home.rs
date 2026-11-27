// SPDX-License-Identifier: MIT OR Apache-2.0
//! A user's files as the tests make them, under a home or beside one, and
//! the paths of a working tree as the adapter lists them.

use std::path::Path;

use ordy_tree_git::Repository;
use ports::{Tree as _, TreeError};

/// Writes each of `files`, a path under the folder `home` and its text,
/// with the folders above it.
pub(crate) fn at_home(home: &Path, files: &[(&str, &str)]) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    for (file, text) in files {
        let place = home.join(file);
        if let Some(above) = place.parent() {
            std::fs::create_dir_all(above)?;
        }
        std::fs::write(place, text)?;
    }
    Ok(())
}

/// Returns the paths of the working tree of the repository at `folder`,
/// in their order.
pub(crate) fn listed(folder: &Path) -> Result<Vec<Vec<u8>>, TreeError> {
    let entries = Repository::open(folder)?.working_tree()?.entries()?;
    Ok(entries
        .into_iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect())
}
