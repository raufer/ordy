// SPDX-License-Identifier: MIT OR Apache-2.0
//! The licences that the notices of the program accept, held to the
//! policy's: `deny.toml` is their home, and `about.toml`, which cargo-about
//! writes the notices by, states the same list.

use toml::de::{DeTable, DeValue};

/// The policy, as committed.
const POLICY: &str = include_str!("../../../../../../deny.toml");

/// cargo-about's configuration, as committed.
const ABOUT: &str = include_str!("../../../../../../about.toml");

/// Returns the strings of the list at `keys` of the TOML document `text`,
/// sorted; none where no list stands there.
fn listed(text: &str, keys: &[&str]) -> Option<Vec<String>> {
    let document = DeTable::parse(text).ok()?;
    let (last, above) = keys.split_last()?;
    let mut table = document.get_ref();
    for key in above {
        let DeValue::Table(inner) = table.get(*key)?.get_ref() else {
            return None;
        };
        table = inner;
    }
    let DeValue::Array(items) = table.get(*last)?.get_ref() else {
        return None;
    };
    let mut names: Vec<String> = items
        .iter()
        .filter_map(|item| match item.get_ref() {
            DeValue::String(name) => Some(name.to_string()),
            DeValue::Integer(_)
            | DeValue::Float(_)
            | DeValue::Boolean(_)
            | DeValue::Datetime(_)
            | DeValue::Array(_)
            | DeValue::Table(_) => None,
        })
        .collect();
    names.sort();
    Some(names)
}

/// The notices accept exactly the licences that the policy allows.
///
/// Scenario: `allow` of `[licenses]` in `deny.toml` and `accepted` of
/// `about.toml` are read as committed, each by a parser of TOML, and set
/// beside each other in the order of their names.
///
/// Expected behavior:
/// - the policy states its list of eight licences;
/// - cargo-about's configuration states the same list, no licence more and
///   none less.
#[test]
fn the_notices_accept_exactly_the_licences_that_the_policy_allows() {
    let allowed = listed(POLICY, &["licenses", "allow"]).unwrap_or_default();
    let accepted = listed(ABOUT, &["accepted"]);

    assert_eq!(allowed.len(), 8);
    assert_eq!(accepted, Some(allowed));
}
