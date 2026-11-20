// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on the hubs, the `AGENTS.md` files that an agent reads from the
//! root down to where it works: the stage `guides` of `verify`.
//!
//! The stage is [`Guides`]. The hubs, the crates and where a hub is owed are
//! read once ([`tree`]);
//! the classes and their allowances are [`class`]'s table. A hub's first
//! line and its map are written by [`generated`], which the example `hubs`
//! runs for `cargo xtask gen`.
//!
//! | Id | What it holds |
//! |---|---|
//! | `GUIDE-001` | every link, path, code name and lint id that a hub names resolves, and every hub is reached from the root hub by links ([`claims`]) |
//! | `GUIDE-002` | each hub inside its class's lines and tokens, at least 2% under them when the change grew it, the allowances along every chain inside 7,800 tokens, and a chain's hubs inside 32 KiB of real bytes ([`budget`]) |
//! | `GUIDE-003` | every part that owes a hub has one, and every hub has a class; the header, and the fixed sections in their order; `## Language` where the class requires it alone; the first line and the map as `cargo xtask gen` writes them ([`shape`]) |
//!
//! The stage runs for a change that touches a hub, `crates/map.toml`, a
//! manifest, which adds or moves a crate, a Rust file, whose first doc
//! paragraph may be a hub's first line and whose items a hub may name, a file
//! that holds a lint, or the tool's sources, and for a change that deletes a
//! file, which a hub may name. It judges the hubs that own a changed path,
//! those of its folder and of each folder above it, and the hubs owed there
//! ([`Scope`]); every hub when the changed set is unknown, as under `--all`,
//! where the hubs that the change grew are still read against its base.

pub mod base;
pub mod budget;
pub mod claims;
pub mod class;
pub mod generated;
pub mod markdown;
pub mod shape;
#[cfg(test)]
mod stub;
pub mod tree;

use std::collections::BTreeSet;
use std::path::Path;

use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::{Outcome, ToolFailure};
use crate::map::table;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::guides::tree::{Tree, hub_folder, hub_path};
use crate::system::System;

/// What the changed set names as the commit it is measured from in a
/// repository with no commit, as [`crate::changed::read`] writes it.
pub const NO_COMMIT: &str = "no commit";

/// The stage that holds every hub true, in its form and inside its allowance.
#[derive(Clone, Copy, Debug)]
pub struct Guides;

impl Stage for Guides {
    fn name(&self) -> &'static str {
        "guides"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn decide(&self, context: &Context) -> Decision {
        match &context.change {
            Change::Unknown(_) => Decision::Run,
            Change::Known { paths, .. }
                if paths.iter().any(|changed| watched(changed, &context.home)) =>
            {
                Decision::Run
            }
            Change::Known { .. } => Decision::Skip(context.change.untouched(
                "no hub, not `crates/map.toml`, no manifest, no Rust file, no file that holds a lint and not the tool's sources, and deletes nothing",
            )),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let tree = match Tree::read(context, system) {
            Ok(tree) => tree,
            Err(failed) => return Outcome::failed(failed),
        };
        let mut outcome = Outcome::default();
        let grown = grown(&tree, context, system).unwrap_or_else(|failed| {
            outcome.failures.push(failed);
            BTreeSet::new()
        });
        let scope = Scope::of(&context.change);
        let defined = defined(&tree, context, system);
        outcome
            .findings
            .extend(claims::findings(&tree, &scope, context, system, &defined));
        outcome
            .findings
            .extend(budget::findings(&tree, &scope, &grown));
        outcome.findings.extend(shape::findings(&tree, &scope));
        outcome
    }

    fn detail(&self, context: &Context) -> Option<String> {
        Some(match &context.change {
            Change::Unknown(_) => "The changed set is unknown, so it judged every hub.".to_owned(),
            Change::Known { from, .. } if from == NO_COMMIT => {
                "The repository holds no commit, so it judged every hub.".to_owned()
            }
            Change::Known { .. } => {
                "It judged the hubs above each changed path, and the hubs owed there.".to_owned()
            }
        })
    }
}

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

/// Returns whether a changed path can change the stage's verdict; `home`
/// is the tool's folder. The root manifest is one of the files that hold a
/// lint, and a Rust file anywhere may give a part its own line or define an
/// item that a hub names.
#[must_use]
pub fn watched(changed: &Changed, home: &str) -> bool {
    let path = changed.path.as_str();
    changed.deleted
        || hub_folder(path).is_some()
        || path.ends_with("/Cargo.toml")
        || path == table::PATH
        || claims::LINT_FILES.contains(&path)
        || path.starts_with(&format!("{home}/src/"))
        || Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "rs")
}

/// The folders of the hubs that the change grew: more characters than at
/// the base, or none there. None when the change is unknown. Under `--all`
/// the change is the one measured against the base.
///
/// # Errors
///
/// Returns git's failure when the base cannot be read.
fn grown(
    tree: &Tree,
    context: &Context,
    system: &dyn System,
) -> Result<BTreeSet<String>, ToolFailure> {
    let Change::Known { from, paths, .. } = context.against() else {
        return Ok(BTreeSet::new());
    };
    let changed: Vec<(&str, String)> = tree
        .hubs
        .keys()
        .map(|folder| (folder.as_str(), hub_path(folder)))
        .filter(|(_, path)| paths.iter().any(|changed| changed.path == *path))
        .collect();
    if from == NO_COMMIT {
        return Ok(changed
            .iter()
            .map(|(folder, _)| (*folder).to_owned())
            .collect());
    }
    let wanted: Vec<&str> = changed.iter().map(|(_, path)| path.as_str()).collect();
    let before = base::texts(system, &context.root, from, &wanted)?;
    Ok(changed
        .iter()
        .filter(|(folder, path)| {
            let now = tree
                .hubs
                .get(*folder)
                .map_or(0, |text| text.chars().count());
            before
                .iter()
                .find(|(old, _)| old == path)
                .is_none_or(|(_, text)| now > text.chars().count())
        })
        .map(|(folder, _)| (*folder).to_owned())
        .collect())
}

/// Every lint id that a file holding a lint names: the tool's sources,
/// `clippy.toml` and the root `Cargo.toml`.
fn defined(tree: &Tree, context: &Context, system: &dyn System) -> BTreeSet<String> {
    let sources = format!("{}/src/", context.home);
    tree.entries
        .iter()
        .filter(|path| path.starts_with(&sources))
        .map(String::as_str)
        .chain(claims::LINT_FILES)
        .filter_map(|path| system.read(&context.root.join(path)).ok())
        .flat_map(|text| claims::ids(&text))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{NO_COMMIT, Scope, watched};
    use crate::changed::{Change, Changed};

    /// A change judges the hubs above each changed path, and an unknown one, or one in a repository with no commit, every hub.
    ///
    /// Scenario: one source file four folders deep changed against `main`; then the changed set is unknown; then the repository holds no commit.
    ///
    /// Expected behavior:
    /// - the root and each of the four folders above the file are judged, and another row and `tools` are not;
    /// - a change of no path judges the root alone;
    /// - an unknown changed set, and a repository with no commit, judge every hub.
    #[test]
    fn a_change_judges_the_hubs_above_each_path_and_an_unknown_one_every_hub() {
        let known = |from: &str, paths: &[&str]| Change::Known {
            base: "main".to_owned(),
            from: from.to_owned(),
            paths: paths
                .iter()
                .map(|path| Changed {
                    path: (*path).to_owned(),
                    deleted: false,
                })
                .collect(),
        };
        let scope = Scope::of(&known("0123", &["crates/faces/cli/src/lib.rs"]));

        for folder in [
            "",
            "crates",
            "crates/faces",
            "crates/faces/cli",
            "crates/faces/cli/src",
        ] {
            assert!(scope.covers(folder), "{folder}");
        }
        assert!(!scope.covers("crates/formats") && !scope.covers("tools"));
        let nothing = Scope::of(&known("0123", &[]));
        assert!(nothing.covers("") && !nothing.covers("crates"));
        assert_eq!(Scope::of(&Change::Unknown(String::new())), Scope::All);
        assert_eq!(Scope::of(&known(NO_COMMIT, &[])), Scope::All);
        assert!(Scope::All.covers("tools"));
    }

    /// Whether a path, changed or deleted as the pair says, wakes the stage.
    fn wakes((path, deleted): (&str, bool)) -> bool {
        let changed = Changed {
            path: path.to_owned(),
            deleted,
        };
        watched(&changed, "tools/xtask")
    }

    /// A hub, the map, a manifest, a Rust file, a file that holds a lint, a source of the tool or a deletion wakes the stage.
    ///
    /// Scenario: the root hub, a hub below, the map, the root manifest, a crate's manifest, `clippy.toml`, a crate's root, a source file that is no root, a test file, an example, a file of the tool's sources that is no Rust file, and a deleted page are each the one changed path.
    ///
    /// Expected behavior:
    /// - each wakes the stage.
    #[test]
    fn a_hub_the_map_a_manifest_a_rust_file_a_lint_s_file_or_a_deletion_wakes_the_stage() {
        for (path, deleted) in [
            ("AGENTS.md", false),
            ("crates/formats/AGENTS.md", false),
            ("crates/map.toml", false),
            ("Cargo.toml", false),
            ("crates/faces/cli/Cargo.toml", false),
            ("clippy.toml", false),
            ("crates/formats/src/lib.rs", false),
            ("crates/formats/src/output/line.rs", false),
            ("tools/xtask/tests/verify/map.rs", false),
            ("crates/formats/examples/schemas.rs", false),
            ("tools/xtask/src/rules/sgconfig.yml", false),
            ("docs/spec/old.md", true),
        ] {
            assert!(wakes((path, deleted)), "{path}");
        }
    }

    /// Any other file leaves the stage asleep.
    ///
    /// Scenario: a page, the lockfile, a file whose name only ends like a hub's, a manifest's namesake, a file whose name only ends like a Rust file's, a file of a folder whose name only begins like the tool's sources, and a file of a crate's sources that is no Rust file are each the one changed path, none deleted.
    ///
    /// Expected behavior:
    /// - none wakes the stage.
    #[test]
    fn another_file_leaves_the_stage_asleep() {
        for path in [
            "docs/spec/output.md",
            "Cargo.lock",
            "docs/NOT-AGENTS.md",
            "crates/formats/NotCargo.toml",
            "crates/formats/src/lib.rst",
            "crates/formats/src/notes-rs",
            "tools/xtask/srcs/lib.md",
            "crates/formats/src/output/schema.json",
        ] {
            assert!(!wakes((path, false)), "{path}");
        }
    }
}
