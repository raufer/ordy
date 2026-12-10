// SPDX-License-Identifier: MIT OR Apache-2.0
//! A released entry is history: an entry of the base altered or removed, a
//! second entry added, and an entry added that is not above the others.

use std::collections::BTreeSet;

use super::{added, findings, is_entry, waiting};
use crate::changed::Changed;
use crate::changelog::release::entry::Entry;
use crate::changelog::release::version::Version;

/// Returns a path that a change adds or alters.
fn kept(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: false,
    }
}

/// Returns a path that a change removes.
fn removed(path: &str) -> Changed {
    Changed {
        path: path.to_owned(),
        deleted: true,
    }
}

/// Returns the entry of `0.minor.patch`, with no change.
fn entry(minor: u64, patch: u64) -> Entry {
    Entry {
        version: Version {
            major: 0,
            minor,
            patch,
            alpha: None,
        },
        day: "2026-11-21".to_owned(),
        changes: Vec::new(),
    }
}

/// Returns the paths that the base holds.
fn holding(paths: &[&str]) -> BTreeSet<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

/// Returns the findings of a change against `main`, each as its line.
fn found(paths: &[Changed], holds: &[&str], entries: &[Entry]) -> Vec<String> {
    findings("main", paths, &holding(holds), entries)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// What mends a change that rewrites a release.
const FIX: &str = "Restore each entry as the base holds it, and add none but the entry of the change's own release, which `cargo xtask release` writes above every release before it.";

/// An entry lies directly under `releases/`, and its name does not open with a dot.
///
/// Scenario: six paths are asked about: an entry; a file in a folder under `releases/`; a file there whose name opens with a dot; the folder itself, with and without `/`; and a file of `changes/`.
///
/// Expected behavior:
/// - `releases/0.1.0.toml` is where an entry lies;
/// - none of `releases/old/0.1.0.toml`, `releases/.DS_Store`, `releases`, `releases/` and `changes/a.toml` is.
#[test]
fn an_entry_lies_directly_under_releases_and_does_not_open_with_a_dot() {
    assert!(is_entry("releases/0.1.0.toml"));
    for path in [
        "releases/old/0.1.0.toml",
        "releases/.DS_Store",
        "releases",
        "releases/",
        "changes/a.toml",
    ] {
        assert!(!is_entry(path), "{path}");
    }
}

/// An entry of the base that a change alters or removes is a finding at that entry.
///
/// Scenario: a change alters `releases/0.1.0.toml` and removes `releases/0.1.1.toml`, both of which the base holds, and alters a file of `changes/` and a dot file under `releases/`, which the base holds too.
///
/// Expected behavior:
/// - one `CHANGE-004` finding at the entry altered, which says that the change alters it, and one at the entry removed, which says that it removes it, in the order of the changed set;
/// - no finding for the file of `changes/` or for the dot file.
#[test]
fn an_entry_of_the_base_that_a_change_alters_or_removes_is_a_finding() {
    let paths = [
        kept("changes/a.toml"),
        kept("releases/.DS_Store"),
        kept("releases/0.1.0.toml"),
        removed("releases/0.1.1.toml"),
    ];
    let holds = [
        "changes/a.toml",
        "releases/.DS_Store",
        "releases/0.1.0.toml",
        "releases/0.1.1.toml",
    ];

    assert_eq!(
        found(&paths, &holds, &[entry(1, 0)]),
        [
            format!(
                "[CHANGE-004] releases/0.1.0.toml:1: The change against `main` alters this entry, which the base holds: a released entry is history. — fix: {FIX}"
            ),
            format!(
                "[CHANGE-004] releases/0.1.1.toml:1: The change against `main` removes this entry, which the base holds: a released entry is history. — fix: {FIX}"
            ),
        ]
    );
}

/// A change adds the entry of one release, above every entry that it leaves.
///
/// Scenario: the tree holds the entries of `0.1.0`, `0.1.1` and `0.2.0`. Four changes are judged: one that adds `0.2.0` alone, the base holding the two others; one that adds `0.1.1` and `0.2.0`; one that adds `0.1.1` alone, below `0.2.0`; and one that touches no entry.
///
/// Expected behavior:
/// - the first and the fourth give no finding, and the first's added entry is `releases/0.2.0.toml`;
/// - the second gives one finding at `releases/0.2.0.toml`, the second entry added, which names the first;
/// - the third gives one finding at `releases/0.1.1.toml`, which names its version and `0.2.0`.
#[test]
fn a_change_adds_the_entry_of_one_release_above_every_entry_that_it_leaves() {
    let entries = [entry(1, 0), entry(1, 1), entry(2, 0)];
    let one = [kept("releases/0.2.0.toml"), kept("CHANGELOG.md")];
    let two = [kept("releases/0.1.1.toml"), kept("releases/0.2.0.toml")];
    let below = [kept("releases/0.1.1.toml")];

    assert_eq!(found(&one, &[], &entries), Vec::<String>::new());
    assert_eq!(added(&one, &holding(&[])), ["releases/0.2.0.toml"]);
    assert_eq!(
        found(&[kept("README.md")], &[], &entries),
        Vec::<String>::new()
    );
    assert_eq!(
        found(&two, &[], &entries),
        [format!(
            "[CHANGE-004] releases/0.2.0.toml:1: The change against `main` adds this entry and `releases/0.1.1.toml`: a change adds the entry of one release at most. — fix: {FIX}"
        )]
    );
    assert_eq!(
        found(&below, &[], &entries),
        [format!(
            "[CHANGE-004] releases/0.1.1.toml:1: The change against `main` adds the entry of `0.1.1`, and the tree holds the entry of `0.2.0`: a release is numbered above every release before it. — fix: {FIX}"
        )]
    );
}

/// An entry that a change removes, or one that the base holds, is not an entry that the change adds.
///
/// Scenario: a change removes `releases/0.3.0.toml`, which the base does not hold, alters `releases/0.1.0.toml`, which it holds, and adds `releases/0.2.0.toml`.
///
/// Expected behavior:
/// - the one entry that the change adds is `releases/0.2.0.toml`.
#[test]
fn an_entry_removed_or_held_by_the_base_is_not_one_that_the_change_adds() {
    let paths = [
        removed("releases/0.3.0.toml"),
        kept("releases/0.1.0.toml"),
        kept("releases/0.2.0.toml"),
    ];

    assert_eq!(
        added(&paths, &holding(&["releases/0.1.0.toml"])),
        ["releases/0.2.0.toml"]
    );
}

/// An entry that a change adds while a file of `changes/` waits beside it is a finding: the file landed after the release was prepared, and would ship in it unsaid.
///
/// Scenario: a change against `main` adds `releases/0.2.0.toml` while `changes/later.toml` and `changes/other.toml` wait; then adds it while none waits; then adds no entry while `changes/later.toml` waits.
///
/// Expected behavior:
/// - the first is one `CHANGE-004` finding at the entry, which names both waiting files and says that the release would ship their changes while its entry and `CHANGELOG.md` leave them out, and whose fix is to prepare the release again from the current `main`;
/// - the second and the third give none: a release that gathered every file, and a change that adds no entry, leave nothing out.
#[test]
fn an_entry_added_while_a_file_of_changes_waits_is_a_finding() {
    let entry = ["releases/0.2.0.toml"];
    let lines = |added: &[&str], files: &[&str]| {
        waiting("main", added, files)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };

    assert_eq!(
        lines(&entry, &["changes/later.toml", "changes/other.toml"]),
        [
            "[CHANGE-004] releases/0.2.0.toml:1: The change against `main` adds this entry while files of `changes/` still wait beside it, `changes/later.toml`, `changes/other.toml`: a release gathers every waiting file, so these landed after it was prepared, and it would ship their changes while its entry and `CHANGELOG.md` leave them out. — fix: Prepare the release again from the current `main`: `cargo xtask release` gathers every file that waits there, those that landed since the release was prepared among them."
        ]
    );
    assert_eq!(lines(&entry, &[]), Vec::<String>::new());
    assert_eq!(lines(&[], &["changes/later.toml"]), Vec::<String>::new());
}
