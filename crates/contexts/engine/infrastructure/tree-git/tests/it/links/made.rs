// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of a checkout without links prepare: a second checkout
//! of a repository, in which git wrote each link as a plain file, and
//! what a working tree holds, entry by entry.

use std::ffi::OsStr;
use std::path::Path;

use ordy_tree_git::Repository;
use ports::{Stands, Tree as _, TreeError};
use ports_suite::tree::Folder;

use crate::git::git;
use crate::room::room;

/// What a repository's own configuration states where its system has no
/// links.
pub(super) const NO_LINKS: &str = "[core]\n\tsymlinks = false\n";

/// Returns a checkout named `name` of the repository `of`, which git
/// clones with `core.symlinks = false` stated for the clone, so that the
/// clone's own configuration states it and each link is written as a
/// plain file that holds the link's text.
pub(super) fn without_links(of: &Folder, name: &str) -> Folder {
    let folder = Folder::fresh(room(), name);
    let cloning = ["clone", "--quiet", "--config", "core.symlinks=false"].map(OsStr::new);
    let places = [of.path().as_os_str(), folder.path().as_os_str()];
    let _ = git(folder.home(), room(), &[&cloning[..], &places[..]].concat());
    folder
}

/// Names what stands at a path of a listing, as a test writes it out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Held {
    /// A file.
    File,
    /// A link to this target.
    Link(Vec<u8>),
    /// A nested tree.
    Nested,
}

/// Returns what the working tree at `top` holds: each path as text, and
/// what stands there.
pub(super) fn held(top: &Path) -> Result<Vec<(String, Held)>, TreeError> {
    let entries = Repository::open(top)?.working_tree()?.entries()?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            let path = String::from_utf8_lossy(entry.path.as_bytes()).into_owned();
            let stands = match entry.stands {
                Stands::File => Held::File,
                Stands::Link(target) => Held::Link(target),
                Stands::Nested => Held::Nested,
            };
            (path, stands)
        })
        .collect())
}

/// Returns the entry of a file at `path`, as [`held`] gives one.
pub(super) fn file(path: &str) -> (String, Held) {
    (path.to_owned(), Held::File)
}

/// Returns the entry of a link at `path` to `target`, as [`held`] gives
/// one.
pub(super) fn link(path: &str, target: &str) -> (String, Held) {
    (path.to_owned(), Held::Link(target.as_bytes().to_vec()))
}

/// Returns what git says of the working tree at `top`, as the user whose
/// home is `home`: a line for each path that is not as the index has it,
/// the ignored ones too.
pub(super) fn status(home: &Path, top: &Path) -> String {
    let said = git(home, top, &["status", "--porcelain", "--ignored"]);
    String::from_utf8_lossy(&said).into_owned()
}

/// Returns what git's index holds at the paths of the working tree at
/// `top`: for each entry its mode, its stage and its path.
pub(super) fn indexed(home: &Path, top: &Path) -> Vec<(String, String, String)> {
    let said = git(home, top, &["ls-files", "--stage"]);
    String::from_utf8_lossy(&said)
        .lines()
        .filter_map(|line| {
            let (before, path) = line.split_once('\t')?;
            let mut parts = before.split(' ');
            let (mode, _id, stage) = (parts.next()?, parts.next()?, parts.next()?);
            Some((mode.to_owned(), stage.to_owned(), path.to_owned()))
        })
        .collect()
}
