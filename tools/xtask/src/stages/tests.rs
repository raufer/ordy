// SPDX-License-Identifier: MIT OR Apache-2.0
//! Names joined as a list in prose.

use super::quoted;

/// Names are joined as a list in prose.
///
/// Scenario: no name, one name, two names and three names are each put in backticks and joined.
///
/// Expected behavior:
/// - no name gives `nothing`;
/// - `a` alone gives `` `a` ``;
/// - `a` and `b` give `` `a` and `b` ``;
/// - `a`, `b` and `c` give `` `a`, `b` and `c` ``.
#[test]
fn names_are_joined_as_a_list_in_prose() {
    assert_eq!(quoted(&[] as &[&str]), "nothing");
    assert_eq!(quoted(&["a"]), "`a`");
    assert_eq!(quoted(&["a", "b"]), "`a` and `b`");
    assert_eq!(quoted(&["a", "b", "c"]), "`a`, `b` and `c`");
}
