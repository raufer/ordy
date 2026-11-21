// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree's own manifests, held to the numbering that
//! `docs/versioning.md` states: the hosts take the workspace's version,
//! every other crate states `0.0.N` with one N, the tool states `0.0.0`,
//! and the Python package states the program's version in its three places.

use toml::de::{DeTable, DeValue};
use xtask::changelog::release::numbers::located;
use xtask::changelog::release::program::{inherits, value_at};

/// The root's manifest.
const ROOT: &str = include_str!("../../../../../../Cargo.toml");

/// The manifest of each member of the workspace, by its folder, in the
/// order of the root's `members`.
const MEMBERS: [(&str, &str); 5] = [
    (
        "crates/hosts/importa",
        include_str!("../../../../../../crates/hosts/importa/Cargo.toml"),
    ),
    (
        "crates/hosts/pymodule",
        include_str!("../../../../../../crates/hosts/pymodule/Cargo.toml"),
    ),
    (
        "crates/faces/cli",
        include_str!("../../../../../../crates/faces/cli/Cargo.toml"),
    ),
    (
        "crates/formats",
        include_str!("../../../../../../crates/formats/Cargo.toml"),
    ),
    ("tools/xtask", include_str!("../../../../Cargo.toml")),
];

/// The two files of the Python package that state the version.
const PYTHON: [(&str, &str); 2] = [
    (
        "python/pyproject.toml",
        include_str!("../../../../../../python/pyproject.toml"),
    ),
    (
        "python/src/importa/version.py",
        include_str!("../../../../../../python/src/importa/version.py"),
    ),
];

/// Returns the text of a file of the tree by its path from the root, of
/// those that state a number.
fn text(path: &str) -> Option<String> {
    if path == "Cargo.toml" {
        return Some(ROOT.to_owned());
    }
    MEMBERS
        .iter()
        .map(|(folder, text)| (format!("{folder}/Cargo.toml"), *text))
        .chain(
            PYTHON
                .iter()
                .map(|(file, text)| ((*file).to_owned(), *text)),
        )
        .find(|(file, _)| file == path)
        .map(|(_, text)| text.to_owned())
}

/// Returns the text that a manifest states at `keys`, one key inside the other.
fn stated(manifest: &str, keys: &[&str]) -> Option<String> {
    let document = DeTable::parse(manifest).ok()?;
    let value = value_at(document.get_ref(), keys)?;
    if let DeValue::String(stated) = value.get_ref() {
        Some(stated.to_string())
    } else {
        None
    }
}

/// The test holds a manifest for every member of the workspace.
///
/// Scenario: the `members` of the root's manifest are read.
///
/// Expected behavior:
/// - they are the five folders whose manifests this file holds, in that order: the two hosts, the two crates that are no host, and the tool.
#[test]
fn the_test_holds_a_manifest_for_every_member_of_the_workspace() {
    let document = DeTable::parse(ROOT).unwrap();
    let members = value_at(document.get_ref(), &["workspace", "members"]).unwrap();
    let DeValue::Array(members) = members.get_ref() else {
        panic!("`members` is a list");
    };
    let listed: Vec<String> = members
        .iter()
        .filter_map(|member| {
            if let DeValue::String(member) = member.get_ref() {
                Some(member.to_string())
            } else {
                None
            }
        })
        .collect();

    assert_eq!(
        listed,
        [
            "crates/hosts/importa",
            "crates/hosts/pymodule",
            "crates/faces/cli",
            "crates/formats",
            "tools/xtask"
        ]
    );
}

/// The hosts take the workspace's version, every other crate states one `0.0.N`, and the tool states `0.0.0`.
///
/// Scenario: the numbers of this tree are read from its own manifests, as `cargo xtask release` reads them, and the version of each member's manifest is read.
///
/// Expected behavior:
/// - the numbers read, with no finding: the program's version, one N of 1 or more, and the Python package's three places at the program's version;
/// - the files that state a number are the root's manifest, the manifests of `cli` and of `formats`, and the Python package's two files;
/// - each host says `version.workspace = true`, and no other member does;
/// - the two crates that are no host state the same `0.0.N`, which is also what the root requires of each, and the tool states `0.0.0`.
#[test]
fn the_hosts_take_the_workspace_s_version_and_every_other_crate_states_one_n() {
    let others: Vec<String> = MEMBERS
        .iter()
        .skip(1)
        .take(3)
        .map(|(folder, _)| format!("{folder}/Cargo.toml"))
        .collect();
    let others: Vec<&str> = others.iter().map(String::as_str).collect();

    let numbers = located(&others, &text).unwrap();

    assert!(numbers.internal.is_some_and(|number| number >= 1));
    assert_eq!(
        numbers.paths(),
        [
            "Cargo.toml",
            "crates/faces/cli/Cargo.toml",
            "crates/formats/Cargo.toml",
            "python/pyproject.toml",
            "python/src/importa/version.py"
        ]
    );
    let inherit: Vec<bool> = MEMBERS.iter().map(|(_, text)| inherits(text)).collect();
    assert_eq!(inherit, [true, true, false, false, false]);
    let internal = numbers.internal.map(|number| format!("0.0.{number}"));
    for (member, requirement) in [(2, "cli"), (3, "formats")] {
        assert_eq!(stated(MEMBERS[member].1, &["package", "version"]), internal);
        assert_eq!(
            stated(ROOT, &["workspace", "dependencies", requirement, "version"]),
            internal
        );
    }
    assert_eq!(
        stated(MEMBERS[4].1, &["package", "version"]),
        Some("0.0.0".to_owned())
    );
}
