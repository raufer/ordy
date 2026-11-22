// SPDX-License-Identifier: MIT OR Apache-2.0
//! A conventional title.

use crate::land::title::conventional;

/// A conventional title is a type, a scope and a summary, and nothing that
/// differs in one place from one.
///
/// Scenario: five titles of the form, among them a `!` and a scope with
/// marks, and seventeen that each differ from one in one place.
///
/// Expected behavior:
/// - `feat(xtask): land`, `fix(ci)!: a break`, `docs(review): a b`,
///   `build(deps): bump x` and `test(xtask-cli.v2/x): y` are conventional;
/// - no scope, a capital or a digit in the type, a space before the scope,
///   an empty scope, a space or a parenthesis in it, no space after the
///   colon, two, a space before the colon, no colon, no summary, a line
///   end in the summary or before it, and an empty title are not.
#[test]
fn a_conventional_title_is_a_type_a_scope_and_a_summary() {
    for title in [
        "feat(xtask): land",
        "fix(ci)!: a break",
        "docs(review): a b",
        "build(deps): bump x",
        "test(xtask-cli.v2/x): y",
    ] {
        assert!(conventional(title), "{title}");
    }
    for title in [
        "fix: no scope",
        "Feat(xtask): a capital",
        "f3at(xtask): a digit",
        "feat (xtask): a space",
        "feat(): empty",
        "feat(a b): a space in it",
        "feat((x)): a parenthesis",
        "feat(xtask):no space",
        "feat(xtask):  two spaces",
        "feat(xtask) : a space",
        "feat(xtask) land",
        "feat(xtask): ",
        "feat(xtask)",
        "feat(xtask): one\ntwo",
        "feat(xtask): one\r",
        "feat(xtask)\n: one",
        "",
    ] {
        assert!(!conventional(title), "{title}");
    }
}
