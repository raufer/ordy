// SPDX-License-Identifier: MIT OR Apache-2.0
//! A user's files as the tests make them, under a home or beside one, and
//! the paths of a working tree, as the adapter lists them and as a test
//! writes out the ones that it expects, alone or each with what stands
//! there.

use std::path::Path;

use ordy_tree_git::Repository;
use ports::{Stands, Tree, TreeError};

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

/// Returns `paths` as a listing gives them.
pub(crate) fn these<const N: usize>(paths: [&str; N]) -> Vec<Vec<u8>> {
    paths.map(|path| path.as_bytes().to_vec()).to_vec()
}

/// Returns the paths of the entries of `tree`, in their order.
pub(crate) fn paths(tree: &impl Tree) -> Result<Vec<Vec<u8>>, TreeError> {
    Ok(tree
        .entries()?
        .into_iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect())
}

/// Returns the paths of the working tree of the repository at `folder`,
/// in their order.
pub(crate) fn listed(folder: &Path) -> Result<Vec<Vec<u8>>, TreeError> {
    paths(&Repository::open(folder)?.working_tree()?)
}

/// Returns what the working tree of the repository at `top` holds: each
/// path as text, and what stands there.
pub(crate) fn held(top: &Path) -> Result<Vec<(String, Stands)>, TreeError> {
    let entries = Repository::open(top)?.working_tree()?.entries()?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            let path = String::from_utf8_lossy(entry.path.as_bytes()).into_owned();
            (path, entry.stands)
        })
        .collect())
}
