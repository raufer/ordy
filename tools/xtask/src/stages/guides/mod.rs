// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints on the hubs, the `AGENTS.md` files that an agent reads from the
//! root down to where it works: the stage `guides` of `verify`.
//!
//! The stage is [`Guides`]. The hubs, the crates and where a hub is owed are
//! read once ([`tree`]), and so are the guides that are no hub, the skills,
//! the patterns and the rule cards ([`roster`]); a guide's Markdown is read
//! by a parser ([`markdown`]); the classes and their allowances are
//! [`class`]'s table, and the lints that a guide may name are
//! [`crate::lints`]'s. A hub's first line and its map are written by
//! [`generated`], which the example `hubs` runs for `cargo xtask gen`.
//!
//! | Id | What it holds |
//! |---|---|
//! | `GUIDE-001` | every link, path, code name and lint id that a guide or a file of the project at the top names resolves, none leads outside the repository, and every hub is reached from the root hub by links ([`claims`]) |
//! | `GUIDE-002` | each hub inside its class's lines and tokens, at least 2% under them when the change grew it, the allowances along every chain inside 7,800 tokens, and a chain's hubs inside 32 KiB of real bytes ([`allowance`]); the rule cards and the skills' descriptions inside what an agent always reads ([`skills::loaded`]) |
//! | `GUIDE-003` | every part that owes a hub has one, and every hub has a class and is a file of its own; the header, and the fixed sections in their order; no raw HTML; `## Language` where the class requires it alone; the first line and the map as `cargo xtask gen` writes them ([`shape`]) |
//! | `GUIDE-004` | a skill's front matter, the sizes of an index, a reference, a pattern and a rule card, no raw HTML in any of them, and each reference linked from its index ([`skills::form`]) |
//! | `GUIDE-005` | no calendar date, no to-do mark and no promise of what is to come in a guide's prose ([`standing::prose`]) |
//! | `GUIDE-007` | no guide prescribes a command that the guard refuses to an agent, a run of a whole tier first among them ([`standing::tiers`]) |
//! | `GUIDE-009` | no `CLAUDE.md` sits in a folder that holds a hub ([`beside`]) |
//! | `GUIDE-011` | a change that removes or moves a file brings the hub nearest above it, or a `Guides-Ack` trailer says why not ([`standing::moved`]) |
//! | `WORD-002` | a name under a hub's `## Language` that has a code name's form is an identifier of the sources that its statement names ([`words::names`]) |
//! | `WORD-003` | a word that one hub's `## Language` owns is owned by no other hub, and the section states what it owns in the form that is read ([`words::owner`]) |
//!
//! The stage runs for a change that touches a hub, a `CLAUDE.md`, a skill,
//! a pattern or a rule card, a file of the project at the top that
//! `GUIDE-001` reads ([`roster::TOP_FILES`]), `crates/map.toml`, a manifest, which adds or
//! moves a crate, a Rust file, whose first doc paragraph may be a hub's
//! first line and whose items a guide may name, or a Python source of the
//! member, whose names the member's hub may state, and for a change that
//! deletes a file, which a guide may name. It
//! judges the hubs that own
//! a changed path, those of its folder and of each folder above it, and the
//! hubs owed there ([`Scope`]); every hub when the changed set is unknown,
//! as under `--all`, where the hubs that the change grew are still read
//! against its base. The guides that are no hub are few, and name paths
//! anywhere in the tree: every one of them is judged whenever the stage
//! runs. The tree is what git holds, and a file that git ignores answers
//! no claim of a guide ([`tree`]).

pub mod allowance;
pub mod beside;
pub mod claims;
pub mod class;
pub mod generated;
pub mod markdown;
pub mod roster;
pub mod shape;
pub mod skills;
pub mod standing;
#[cfg(test)]
mod stub;
pub mod tree;
pub mod words;

use std::collections::BTreeSet;
use std::path::Path;

use crate::base;
use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::Finding;
use crate::finding::{Outcome, ToolFailure};
use crate::map::table;
use crate::stage::{Decision, Kind, Stage};
use crate::stages::guides::roster::Guide;
use crate::stages::guides::standing::{moved, prose, tiers};
use crate::stages::guides::tree::{Tree, hub_folder, hub_path};
use crate::stages::python::MEMBER;
use crate::stages::python::held::is_source;
use crate::system::System;

/// What the stage reads of the base, as a failure of git names it.
const READING: &str = "the hubs' text at the base, which tells which hub the change grew,";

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
                if paths.iter().any(watched) =>
            {
                Decision::Run
            }
            Change::Known { .. } => Decision::Skip(context.change.untouched(
                "no hub, no `CLAUDE.md`, no skill, pattern or rule card, no file at the top that `GUIDE-001` reads, not `crates/map.toml`, no manifest, no Rust file and no Python source of the member, and deletes nothing",
            )),
        }
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let tree = match Tree::read(context, system) {
            Ok(tree) => tree,
            Err(failed) => return Outcome::failed(failed),
        };
        let others = match roster::read(&tree, context, system) {
            Ok(others) => others,
            Err(failed) => return Outcome::failed(failed),
        };
        let named = match roster::top_files(&tree, context, system) {
            Ok(top) => [others.clone(), top].concat(),
            Err(failed) => return Outcome::failed(failed),
        };
        let mut outcome = Outcome::default();
        let grown = grown(&tree, context, system).unwrap_or_else(|failed| {
            outcome.failures.push(failed);
            BTreeSet::new()
        });
        let scope = Scope::of(&context.change);
        outcome
            .findings
            .extend(claims::findings(&tree, &scope, &named, context, system));
        outcome
            .findings
            .extend(allowance::findings(&tree, &scope, &grown));
        outcome.findings.extend(shape::findings(&tree, &scope));
        outcome.findings.extend(beside::findings(&tree, &scope));
        outcome
            .findings
            .extend(skills::form::findings(&tree, &others));
        outcome.findings.extend(skills::loaded::findings(&others));
        outcome.findings.extend(said(&tree, &scope, &others));
        match moved::findings(&tree, context, system) {
            Ok(found) => outcome.findings.extend(found),
            Err(failed) => outcome.failures.push(failed),
        }
        outcome
            .findings
            .extend(words::owner::findings(&tree, &scope));
        outcome
            .findings
            .extend(words::names::findings(&tree, &scope, context, system));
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

/// The findings of what a guide's text says, whatever the guide: a date, a
/// to-do mark or a promise in its prose, and a command that the guard
/// refuses among those it prescribes; over the hubs that `scope` judges and
/// each of `others`.
fn said(tree: &Tree, scope: &Scope, others: &[Guide]) -> Vec<Finding> {
    let hubs = tree
        .hubs
        .iter()
        .filter(|(folder, _)| scope.covers(folder))
        .map(|(folder, text)| Guide::hub(&hub_path(folder), text));
    hubs.chain(others.iter().cloned())
        .flat_map(|guide| {
            let mut found = prose::findings(&guide);
            found.extend(tiers::findings(&guide));
            found
        })
        .collect()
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

/// Returns whether a changed path can change the stage's verdict. A
/// manifest, the root's too, adds or moves a crate, a Rust file anywhere
/// may give a part its own line, define an item that a guide names, or be
/// the table of the lints, and a Python source of the member may define a
/// name that the member's hub states.
#[must_use]
pub fn watched(changed: &Changed) -> bool {
    let path = changed.path.as_str();
    changed.deleted
        || hub_folder(path).is_some()
        || beside::names(path)
        || roster::watched(path)
        || path.rsplit('/').next() == Some("Cargo.toml")
        || path == table::PATH
        || Path::new(path)
            .extension()
            .is_some_and(|extension| extension == "rs")
        || (path.starts_with(&format!("{MEMBER}/")) && is_source(path))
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
    let before = base::texts(system, &context.root, from, &wanted, READING)?;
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

#[cfg(test)]
mod tests {
    use super::{NO_COMMIT, Scope, said, watched};
    use crate::changed::{Change, Changed};
    use crate::stages::guides::roster::{Guide, Kind};
    use crate::stages::guides::tree::Tree;
    use std::collections::BTreeSet;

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

    /// What a guide's text says is judged in the hubs that the change judges and in every guide that is no hub, and in no hub out of scope.
    ///
    /// Scenario: the hubs of `tools` and of `docs`, and a pattern, each hold a date in their prose and prescribe `cargo test` in a fenced block; the change judges the root and `tools`.
    ///
    /// Expected behavior:
    /// - four findings: the date and the run in the pattern, and the date and the run in the hub of `tools`;
    /// - the hub of `docs`, out of scope, gives none.
    #[test]
    fn what_a_guide_says_is_judged_in_the_hubs_in_scope_and_in_every_other_guide() {
        let text = "A part, since 2026-11-20.\n\n```sh\ncargo test\n```\n";
        let mut tree = Tree::default();
        for folder in ["tools", "docs"] {
            tree.hubs.insert(folder.to_owned(), text.to_owned());
        }
        let pattern = Guide {
            path: ".agents/patterns/one-value.md".to_owned(),
            kind: Kind::Pattern,
            text: text.to_owned(),
        };
        let scope = Scope::Owners(BTreeSet::from([String::new(), "tools".to_owned()]));

        let mut places: Vec<String> = said(&tree, &scope, &[pattern])
            .iter()
            .map(|finding| format!("[{}] {}:{}", finding.lint, finding.path, finding.line))
            .collect();
        places.sort();

        assert_eq!(
            places,
            [
                "[GUIDE-005] .agents/patterns/one-value.md:1",
                "[GUIDE-005] tools/AGENTS.md:1",
                "[GUIDE-007] .agents/patterns/one-value.md:4",
                "[GUIDE-007] tools/AGENTS.md:4",
            ]
        );
    }

    /// Whether a path, changed or deleted as the pair says, wakes the stage.
    fn wakes((path, deleted): (&str, bool)) -> bool {
        let changed = Changed {
            path: path.to_owned(),
            deleted,
        };
        watched(&changed)
    }

    /// A hub, a `CLAUDE.md`, the map, a manifest, a Rust file or a deletion wakes the stage.
    ///
    /// Scenario: the root hub, a hub below, a `CLAUDE.md` at the top and one below, the map, the root manifest, a crate's manifest, a crate's root, a source file that is no root, a test file, an example, and a deleted page are each the one changed path.
    ///
    /// Expected behavior:
    /// - each wakes the stage.
    #[test]
    fn a_hub_a_claude_md_the_map_a_manifest_a_rust_file_or_a_deletion_wakes_the_stage() {
        for (path, deleted) in [
            ("AGENTS.md", false),
            ("crates/formats/AGENTS.md", false),
            ("CLAUDE.md", false),
            ("crates/faces/CLAUDE.md", false),
            ("crates/map.toml", false),
            ("Cargo.toml", false),
            ("crates/faces/cli/Cargo.toml", false),
            ("crates/formats/src/lib.rs", false),
            ("crates/formats/src/output/line.rs", false),
            ("tools/xtask/tests/verify/map.rs", false),
            ("crates/formats/examples/schemas.rs", false),
            ("docs/spec/old.md", true),
        ] {
            assert!(wakes((path, deleted)), "{path}");
        }
    }

    /// A skill, a pattern and a rule card wake the stage too.
    ///
    /// Scenario: a skill's index, a reference of a skill, a script in a skill's folder, a pattern and a rule card are each the one changed path, none deleted.
    ///
    /// Expected behavior:
    /// - each wakes the stage.
    #[test]
    fn a_skill_a_pattern_and_a_rule_card_wake_the_stage() {
        for path in [
            ".agents/skills/writing-tests/SKILL.md",
            ".agents/skills/writing-tests/references/form.md",
            ".agents/skills/writing-tests/run.sh",
            ".agents/patterns/decide-apart-from-apply.md",
            ".claude/rules/landing.md",
        ] {
            assert!(wakes((path, false)), "{path}");
        }
    }

    /// A Python source of the member wakes the stage, and no other Python file does.
    ///
    /// Scenario: a module of the member, a test file of it and a stub of it are each the one changed path; then a Python file under `tools/` and one of a copy under `upstream/`.
    ///
    /// Expected behavior:
    /// - each of the member's three wakes the stage: the member's hub may state a name that the file defines;
    /// - the two others do not.
    #[test]
    fn a_python_source_of_the_member_wakes_the_stage_and_no_other_python_file() {
        for path in [
            "python/src/importa/version.py",
            "python/tests/test_version.py",
            "python/src/importa/_native.pyi",
        ] {
            assert!(wakes((path, false)), "{path}");
        }
        for path in ["tools/probe.py", "upstream/grimp/tests/test_a.py"] {
            assert!(!wakes((path, false)), "{path}");
        }
    }

    /// Any other file leaves the stage asleep.
    ///
    /// Scenario: a page, the lockfile, Clippy's configuration, a file whose name only ends like a hub's, one whose name only ends like `CLAUDE.md` and one whose name only begins like it, a manifest's namesake and a file whose name only begins like a manifest's, a file whose name only ends like a Rust file's, a file of the tool's sources that is no Rust file, a file of a crate's sources that is no Rust file, a file under `.claude` that is no rule card, a file under `.agents` that is in none of its three folders, two files of the Python member that are no Python source, a Python file under `tools/` and one of a copy under `upstream/` are each the one changed path, none deleted.
    ///
    /// Expected behavior:
    /// - none wakes the stage.
    #[test]
    fn another_file_leaves_the_stage_asleep() {
        for path in [
            "docs/spec/output.md",
            "Cargo.lock",
            "clippy.toml",
            "docs/NOT-AGENTS.md",
            "docs/NOT-CLAUDE.md",
            "docs/CLAUDE.md.txt",
            "crates/formats/NotCargo.toml",
            "crates/formats/Cargo.toml.orig",
            "crates/formats/src/lib.rst",
            "crates/formats/src/notes-rs",
            "tools/xtask/src/rules/sgconfig.yml",
            "crates/formats/src/output/schema.json",
            ".claude/settings.json",
            ".agents/README.md",
            "python/pyproject.toml",
            "python/src/importa/py.typed",
            "tools/probe.py",
            "upstream/grimp/tests/test_a.py",
        ] {
            assert!(!wakes((path, false)), "{path}");
        }
    }
}
