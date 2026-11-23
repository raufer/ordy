// SPDX-License-Identifier: MIT OR Apache-2.0
//! A user as the tests make one: the files of a home, the user that the
//! variables of a process name, and the paths of a working tree read as a
//! user.

use std::ffi::OsStr;
use std::path::Path;

use ordy_tree_git::{Repository, User};
use ports::{Tree as _, TreeError};

/// Writes each of `files`, a path under the home `home` and its text, with
/// the folders above it.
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

/// Returns the user that `variables` name, as a process that holds them
/// and no other variable gives them.
pub(crate) fn user_of(variables: &[(&str, &OsStr)]) -> User {
    User::found_by(|name| {
        variables
            .iter()
            .find(|(named, _)| *named == name)
            .map(|(_, value)| value.to_os_string())
    })
}

/// Returns the paths of the working tree of the repository at `folder`,
/// read as `user`.
pub(crate) fn listed_as(folder: &Path, user: &User) -> Result<Vec<Vec<u8>>, TreeError> {
    let entries = Repository::open(folder, user)?.working_tree()?.entries()?;
    Ok(entries
        .into_iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect())
}
