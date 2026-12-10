// SPDX-License-Identifier: MIT OR Apache-2.0
//! Dependabot's file, `.github/dependabot.yml`, held to its shape on its
//! parsed document: which of the tree's ecosystems it is given, and what
//! each entry states.

use serde_json::Value;

use crate::ci::text::read;

/// The file, as committed.
const DEPENDABOT: &str = include_str!("../../../../../../.github/dependabot.yml");

/// The lock file of the workspace's crates, which the first entry is for.
const CARGO_LOCK: &str = include_str!("../../../../../../Cargo.lock");

/// The lock file of the Python member, which the third entry is for.
const UV_LOCK: &str = include_str!("../../../../../../python/uv.lock");

/// The crates, the workflows' actions and the Python member each have their
/// entry in Dependabot's file, each weekly, with a cooldown of seven days
/// and one group of every update; the compiler and the lock of perch have
/// none.
///
/// Scenario: the committed file is parsed. What Dependabot is given is the
/// tree's crates, whose lock file is at the top; the actions of its
/// workflows; and the Python member, whose lock file is under `python/`.
/// Both lock files are read at build time, so each is there.
///
/// Expected behavior:
/// - the two lock files hold text;
/// - the file is of version 2;
/// - its entries are exactly three, in this order: `cargo` at `/`,
///   `github-actions` at `/`, and `uv` at `/python`; so none is for
///   `rust-toolchain`, the compiler, and none for `npm`, the lock of perch
///   under `tools/xtask/perch/`;
/// - each entry is proposed weekly, waits seven days before it proposes a
///   version, and holds one group, whose one pattern is `*`.
#[test]
fn the_crates_the_actions_and_the_python_member_each_have_an_entry_with_a_cooldown_and_a_group() {
    let document = read(".github/dependabot.yml", DEPENDABOT).expect("the text is read");
    let entries: &[Value] = document
        .get("updates")
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice);
    let text = |entry: &Value, at: &str| {
        entry
            .pointer(at)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };

    assert!(!CARGO_LOCK.is_empty() && !UV_LOCK.is_empty());
    assert_eq!(document.get("version"), Some(&Value::from(2)));
    let named: Vec<(String, String)> = entries
        .iter()
        .map(|entry| (text(entry, "/package-ecosystem"), text(entry, "/directory")))
        .collect();
    assert_eq!(
        named,
        [
            ("cargo".to_owned(), "/".to_owned()),
            ("github-actions".to_owned(), "/".to_owned()),
            ("uv".to_owned(), "/python".to_owned()),
        ]
    );
    for entry in entries {
        let ecosystem = text(entry, "/package-ecosystem");
        assert_eq!(text(entry, "/schedule/interval"), "weekly", "{ecosystem}");
        assert_eq!(
            entry.pointer("/cooldown/default-days"),
            Some(&Value::from(7)),
            "{ecosystem}"
        );
        let groups: Vec<&Value> = entry
            .get("groups")
            .and_then(Value::as_object)
            .map_or_default(|groups| groups.values().collect());
        assert_eq!(groups.len(), 1, "{ecosystem}");
        assert_eq!(
            groups[0].get("patterns"),
            Some(&Value::from(vec!["*"])),
            "{ecosystem}"
        );
    }
}
