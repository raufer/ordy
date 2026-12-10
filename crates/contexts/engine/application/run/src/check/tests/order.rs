// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which refusal a check gives where several hold: the configuration's, then the history's, then the files not read whole (1.5 of `docs/spec/check.md`).

use ports::{MemoryProjects, MemoryRevisions};

use super::{commit, engine, history, judged};
use crate::check::Unjudged;

/// A change whose head holds a file that it adds and does not read whole.
const HEAD: [(&str, &str); 3] = [
    ("shop/__init__.py", ""),
    ("shop/a.py", "x = 1\n"),
    ("shop/broken.py", "def (\n"),
];

/// Where the configuration, the history and a file not read whole each refuse the check, the configuration's refusal comes first, then the history's, then the file's.
///
/// Scenario: a change adds `shop/broken.py`, which does not parse, beside an `ordy.toml` that holds the key `rules`, in a history whose remote has no default branch; then the `ordy.toml` is empty; then the history has its default branch.
///
/// Expected behavior:
/// - the first is refused `unknown_key`, the second `no_default_base`, and the third `unread_change`.
#[test]
fn the_configuration_refuses_before_the_history_and_the_history_before_a_file() {
    let keyed = [HEAD.as_slice(), &[("ordy.toml", "rules = 1\n")]].concat();
    let empty = [HEAD.as_slice(), &[("ordy.toml", "")]].concat();
    let base = &HEAD[..2];
    let projects = MemoryProjects::new()
        .with_keys(b"rules = 1\n", &[], Ok(Some(vec!["rules".to_owned()])))
        .with_keys(b"", &[], Ok(Some(Vec::new())));
    let undefaulted = |head: &[(&str, &str)]| {
        MemoryRevisions::new()
            .with("c1", commit("c1", base))
            .with_parents("c2", commit("c2", head), &["c1"])
            .named("HEAD", "c2")
            .named("origin/main", "c1")
    };

    let configured = judged(&engine(&keyed, undefaulted(&keyed), projects.clone()));
    let historied = judged(&engine(&empty, undefaulted(&empty), projects.clone()));
    let unread = judged(&engine(&empty, history(base, &empty), projects));

    assert!(
        matches!(configured, Err(Unjudged::UnknownKey { .. })),
        "{configured:?}"
    );
    assert!(
        matches!(historied, Err(Unjudged::NoDefaultBase { .. })),
        "{historied:?}"
    );
    assert!(
        matches!(unread, Err(Unjudged::UnreadChange { .. })),
        "{unread:?}"
    );
}
