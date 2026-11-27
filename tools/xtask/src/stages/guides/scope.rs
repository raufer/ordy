// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which hubs a run judges, and which changed paths wake the stage.

use std::collections::BTreeSet;
use std::path::Path;

use crate::changed::{Change, Changed};
use crate::map::table;
use crate::stages::guides::skills::reserved;
use crate::stages::guides::tree::hub_folder;
use crate::stages::guides::{beside, roster};
use crate::stages::python::MEMBER;
use crate::stages::python::held::is_source;

/// What the changed set names as the commit it is measured from in a
/// repository with no commit, as [`crate::changed::read`] writes it.
pub const NO_COMMIT: &str = "no commit";

/// Names the hubs that a run judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every hub: the changed set is unknown, or the repository holds no
    /// commit.
    All,
    /// The hubs of these folders, from the top: each changed path's folder
    /// and every folder above it.
    Owners(BTreeSet<String>),
}

impl Scope {
    /// Returns the scope of a change. A deleted path counts as a change to
    /// the hubs above it.
    #[must_use]
    pub fn of(change: &Change) -> Self {
        let Change::Known { paths, from, .. } = change else {
            return Self::All;
        };
        if from == NO_COMMIT {
            return Self::All;
        }
        let mut owners = BTreeSet::from([String::new()]);
        for changed in paths {
            let mut folder = changed
                .path
                .rsplit_once('/')
                .map_or("", |(folder, _)| folder);
            while !folder.is_empty() {
                owners.insert(folder.to_owned());
                folder = folder.rsplit_once('/').map_or("", |(above, _)| above);
            }
        }
        Self::Owners(owners)
    }

    /// Returns whether the run judges the hub in `folder`.
    #[must_use]
    pub fn covers(&self, folder: &str) -> bool {
        match self {
            Self::All => true,
            Self::Owners(owners) => owners.contains(folder),
        }
    }
}

/// Returns whether a changed path can change the stage's answer. A
/// manifest, the root's too, adds or moves a crate, a Rust file anywhere
/// may give a part its own line, define an item that a guide names, or be
/// the table of the lints, a Python source of the member may define a
/// name that the member's hub states, and a skill or a command file of a
/// harness may take a name that the harness keeps.
#[must_use]
pub fn watched(changed: &Changed) -> bool {
    let path = changed.path.as_str();
    changed.deleted
        || hub_folder(path).is_some()
        || beside::names(path)
        || roster::watched(path)
        || reserved::watched(path)
        || path.rsplit('/').next() == Some("Cargo.toml")
        || path == table::PATH
        || Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "rs")
        || (path.starts_with(&format!("{MEMBER}/")) && is_source(path))
}
