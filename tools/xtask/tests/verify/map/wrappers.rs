// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wrappers that `deny.toml` names, held to the map: each crate of ours
//! that a supplier's line names as a wrapper is a member of the workspace or
//! a crate that `crates/map.toml` says what it holds, so that a crate to come
//! is placed in the map before the policy lets it wrap anything.

use toml::Spanned;
use toml::de::{DeTable, DeValue};
use xtask::changelog::release::program::value_at;

/// What every crate of ours is named, before its folder.
const OURS: &str = "importa-";

/// Returns the strings of the list at `keys` of the TOML `text`, or of
/// `field` of each table of that list when `field` is given; a value of
/// another kind gives nothing.
fn strings(text: &str, keys: &[&str], field: Option<&str>) -> Vec<String> {
    let Ok(document) = DeTable::parse(text) else {
        return Vec::new();
    };
    let Some(list) = value_at(document.get_ref(), keys) else {
        return Vec::new();
    };
    let DeValue::Array(items) = list.get_ref() else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for item in items {
        if let Some(field) = field
            && let DeValue::Table(table) = item.get_ref()
        {
            found.extend(strings_of(value_at(table, &[field]).map(Spanned::get_ref)));
        } else if field.is_none()
            && let DeValue::String(text) = item.get_ref()
        {
            found.push(text.to_string());
        }
    }
    found
}

/// Returns the strings of a list value; nothing for any other value.
fn strings_of(value: Option<&DeValue<'_>>) -> Vec<String> {
    let Some(DeValue::Array(items)) = value else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            if let DeValue::String(text) = item.get_ref() {
                Some(text.to_string())
            } else {
                None
            }
        })
        .collect()
}

/// Returns the places of the crates that the map's `[crate."…"]` sections
/// name, as the parser reads them.
fn sections(map: &str) -> Vec<String> {
    let Ok(document) = DeTable::parse(map) else {
        return Vec::new();
    };
    let Some(crates) = value_at(document.get_ref(), &["crate"]) else {
        return Vec::new();
    };
    let DeValue::Table(crates) = crates.get_ref() else {
        return Vec::new();
    };
    crates
        .iter()
        .map(|(place, _)| place.get_ref().to_string())
        .collect()
}

/// Every crate of ours that `deny.toml` names as a wrapper is a member of the workspace or has its section in the map.
///
/// Scenario: the wrappers of every line of `[bans] deny` in `deny.toml` are read, and of them the crates of ours, named `importa-` and their folder; the members of the root manifest and the sections of the crates of `crates/map.toml` are read beside them, each file as the tree holds it.
///
/// Expected behavior:
/// - the policy names crates of ours as wrappers, and the map holds sections of crates;
/// - each crate of ours that the policy names is a member whose folder is its own, or a crate at a place of the map whose last part is its folder.
#[test]
fn every_crate_of_ours_that_the_policy_names_as_a_wrapper_is_one_that_the_map_places() {
    let policy = include_str!("../../../../../deny.toml");
    let manifest = include_str!("../../../../../Cargo.toml");
    let map = include_str!("../../../../../crates/map.toml");
    let mut ours: Vec<String> = strings(policy, &["bans", "deny"], Some("wrappers"))
        .into_iter()
        .filter(|wrapper| wrapper.starts_with(OURS))
        .collect();
    ours.sort();
    ours.dedup();
    let members = strings(manifest, &["workspace", "members"], None);
    let placed = sections(map);
    let unplaced: Vec<&String> = ours
        .iter()
        .filter(|wrapper| {
            let folder = wrapper.strip_prefix(OURS).unwrap_or_default();
            let member = members
                .iter()
                .any(|member| member.rsplit('/').next() == Some(folder));
            let section = placed
                .iter()
                .any(|place| place.rsplit('.').next() == Some(folder));
            !member && !section
        })
        .collect();

    assert!(
        !ours.is_empty() && !placed.is_empty(),
        "{ours:?} {placed:?}"
    );
    assert_eq!(unplaced, Vec::<&String>::new());
}
