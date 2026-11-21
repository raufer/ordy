// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tree's own manifests, held to the numbering that
//! `docs/versioning.md` states: the hosts alone take the workspace's
//! version, every other crate states `0.0.N` with one N, the tool states
//! `0.0.0`, and the Python package states the program's version in its
//! three places.
//!
//! The members are read from the root's manifest, and each manifest from
//! the tree, so that a crate which joins the workspace is held from the
//! change that adds it, with no list here to extend.

use std::path::Path;

use toml::de::{DeTable, DeValue};
use xtask::changelog::release::numbers::located;
use xtask::changelog::release::program::{inherits, value_at};

/// Returns the text of the file at `path`, from the repository's top; none
/// when the tree holds no such text.
fn text(path: &str) -> Option<String> {
    let top = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::read_to_string(top.join(path)).ok()
}

/// Returns the text that the manifest at `path` states at `keys`, one key inside the other.
fn stated(path: &str, keys: &[&str]) -> Option<String> {
    let manifest = text(path)?;
    let document = DeTable::parse(&manifest).ok()?;
    let value = value_at(document.get_ref(), keys)?;
    if let DeValue::String(stated) = value.get_ref() {
        Some(stated.to_string())
    } else {
        None
    }
}

/// Returns the manifest of each member of the workspace, from the top, in the order of the root's `members`.
fn manifests() -> Vec<String> {
    let root = text("Cargo.toml").unwrap_or_default();
    let Ok(document) = DeTable::parse(&root) else {
        return Vec::new();
    };
    let Some(DeValue::Array(members)) =
        value_at(document.get_ref(), &["workspace", "members"]).map(toml::Spanned::get_ref)
    else {
        return Vec::new();
    };
    members
        .iter()
        .filter_map(|member| {
            if let DeValue::String(folder) = member.get_ref() {
                Some(format!("{folder}/Cargo.toml"))
            } else {
                None
            }
        })
        .collect()
}

/// The hosts alone take the workspace's version, every other crate states one `0.0.N`, and the tool states `0.0.0`.
///
/// Scenario: the members of the workspace are read from the root's manifest, each member's manifest from the tree, and the numbers of the tree as `cargo xtask release` reads them.
///
/// Expected behavior:
/// - the root lists the program, `crates/hosts/importa`, and one member outside `crates/`, the tool;
/// - the numbers read, with no finding: the program's version, one N of 1 or more in every crate that is no host and in every requirement of the workspace on a crate of its own, and the Python package's three places at the program's version;
/// - a member takes the workspace's version when it lies under `crates/hosts/`, and in no other case;
/// - each crate under `crates/` that is no host states that one `0.0.N`, and the tool states `0.0.0`.
#[test]
fn the_hosts_alone_take_the_workspace_s_version_and_every_other_crate_states_one_n() {
    let manifests = manifests();
    let program = "crates/hosts/importa/Cargo.toml";
    let tools: Vec<&str> = manifests
        .iter()
        .map(String::as_str)
        .filter(|path| !path.starts_with("crates/"))
        .collect();
    assert!(manifests.iter().any(|path| path == program));
    assert_eq!(tools, ["tools/xtask/Cargo.toml"]);
    let others: Vec<&str> = manifests
        .iter()
        .map(String::as_str)
        .filter(|path| *path != program && !tools.contains(path))
        .collect();

    let numbers = located(&others, tools[0], &text).unwrap();

    let internal = numbers.internal.map(|number| format!("0.0.{number}"));
    assert!(numbers.internal.is_some_and(|number| number >= 1));
    for path in &manifests {
        let manifest = text(path).unwrap_or_default();
        let host = path.starts_with("crates/hosts/");
        assert_eq!(inherits(&manifest), host, "{path}");
        if !host && path.starts_with("crates/") {
            assert_eq!(stated(path, &["package", "version"]), internal, "{path}");
        }
    }
    assert_eq!(
        stated(tools[0], &["package", "version"]),
        Some("0.0.0".to_owned())
    );
}
