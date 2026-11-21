// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads what the base of a change holds of the changelog: which of the
//! change's paths it held, the table of surfaces as it stood, and what each
//! change's file said there.
//!
//! The base is read from git, at the commit that the change is measured
//! from, and only as far as the change asks: a change that touches no
//! change's file, no file of a surface and not the table starts no program.
//! A base that names no commit, as in a repository without one, holds
//! nothing. A base whose table does not read holds no surface, and a base
//! whose change's file does not read said nothing in it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::changed::git;
use crate::changelog::form::{self, Said};
use crate::changelog::surfaces::{self, Surface};
use crate::finding::ToolFailure;
use crate::system::{Invocation, System};

/// What this file reads from git, as a failure of git names it.
const READING: &str = "the base of the change";

/// Holds what the base of a change holds of the changelog.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Base {
    /// The paths, of those asked about, that the base holds.
    pub holds: BTreeSet<String>,
    /// The rows of the base's table of surfaces, when the change touches the
    /// table; none when it does not, and the base's rows are the tree's.
    pub rows: Option<Vec<Surface>>,
    /// What each change's file that was asked about said at the base, by
    /// its path.
    pub said: BTreeMap<String, Said>,
}

/// Names what a change asks of its base.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    /// The table of surfaces, from the root, when the change touches it.
    pub table: Option<String>,
    /// The files of `changes/` that the change adds, alters or removes.
    pub files: Vec<String>,
    /// The other paths of the change whose standing at the base matters:
    /// the files of a surface that it adds, alters or removes.
    pub stated: Vec<String>,
    /// The entries of releases that the change adds, alters or removes.
    pub entries: Vec<String>,
}

impl Asked {
    /// Returns whether the change asks nothing of its base.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.table.is_none()
            && self.files.is_empty()
            && self.stated.is_empty()
            && self.entries.is_empty()
    }
}

/// Reads what the commit `from` holds of what `asked` names.
///
/// # Errors
///
/// Returns a failure of `git` when it cannot run or fails.
pub fn read(
    system: &dyn System,
    root: &Path,
    from: &str,
    asked: &Asked,
) -> Result<Base, ToolFailure> {
    let mut base = Base {
        rows: asked.table.as_ref().map(|_| Vec::new()),
        ..Base::default()
    };
    if asked.is_empty() || !names_a_commit(system, root, from) {
        return Ok(base);
    }
    let mut listed = vec!["ls-tree", "-r", "-z", "--name-only", from, "--"];
    listed.extend(asked.table.iter().map(String::as_str));
    listed.extend(asked.files.iter().map(String::as_str));
    listed.extend(asked.stated.iter().map(String::as_str));
    listed.extend(asked.entries.iter().map(String::as_str));
    base.holds = git(system, root, &listed, READING)?
        .stdout
        .split('\0')
        .map(str::to_owned)
        .collect();
    let shown = |path: &str| {
        git(
            system,
            root,
            &["show", &format!("{from}:./{path}")],
            READING,
        )
        .map(|output| output.stdout)
    };
    if let Some(path) = asked
        .table
        .as_ref()
        .filter(|path| base.holds.contains(*path))
    {
        base.rows = Some(
            surfaces::read(path, &shown(path)?).map_or_else(|_| Vec::new(), |table| table.rows),
        );
    }
    for path in asked.files.iter().filter(|path| base.holds.contains(*path)) {
        base.said
            .insert(path.clone(), form::read(path, &shown(path)?).said);
    }
    Ok(base)
}

/// Whether `from` may name a commit: git says that it does, or git cannot be
/// asked, and the read that follows then gives git's own failure.
fn names_a_commit(system: &dyn System, root: &Path, from: &str) -> bool {
    let commit = format!("{from}^{{commit}}");
    system
        .run(&Invocation::new(
            "git",
            &["rev-parse", "--verify", "--quiet", &commit],
            root,
        ))
        .map_or(true, |output| output.succeeded())
}
