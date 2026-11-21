// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which functions of a file are tests, said once for every lint of tests.
//!
//! - **A Rust test** is a function that [`crate::syntax::rust::TEST`]
//!   matches: one under an attribute that makes a test, in the file itself
//!   or in a `mod` with a body, where the compiler's harness collects from;
//!   never in a function's body or another block. An attribute makes a test
//!   when its path ends in `test`, such as `#[test]` and `#[tokio::test]`,
//!   or when it is a `cfg_attr` one of whose attributes makes a test, and so
//!   on down through a `cfg_attr` inside it; the condition of a `cfg_attr`
//!   never makes one, and the reader does not weigh it, so a test under a
//!   condition that never holds is still judged. A name may be written
//!   raw, as `r#test` and `r#cfg_attr` are: it is the same name to the
//!   compiler, and to the reader. The standard `test` is followed by that
//!   name alone, so a `use` that gives it another is refused where it
//!   stands, as the stage `source`'s own finding
//!   ([`crate::syntax::rust::RENAMED`]). Its name is the `mod`s around it
//!   and its own name, joined with `::`.
//! - **A Python test** is a function whose name opens with `test`, at the
//!   top of its file or in a class, and in no other function. Its name is
//!   the classes around it and its own name, joined with `::`.
//!
//! **What a reader of syntax does not see,** so that such a test is judged
//! by no lint of tests, and review holds it: a test that a macro makes,
//! since a macro's arguments are tokens to it and hold no function; a test
//! under an attribute macro of another crate that makes a test, such as
//! `#[rstest]` and `#[test_case]`; a function that an assignment or a
//! decorator makes; and which classes and files pytest collects, which
//! follows their names and a project's own setting.

use crate::syntax::found::Match;

/// Holds one test function of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named<'a> {
    /// Its name in its file: what is around it and its own name, joined
    /// with `::`.
    pub name: String,
    /// The match of the function itself.
    pub found: &'a Match,
}

/// Whether `outer` is a class, a function or a `mod` that holds `inner` and
/// is not `inner` itself.
fn around(outer: &Match, inner: &Match) -> bool {
    matches!(
        outer.rule.as_str(),
        "python-def" | "python-class" | "rust-scope"
    ) && outer.holds(inner.start, inner.end)
        && (outer.start, outer.end) != (inner.start, inner.end)
}

/// Returns the test functions among the matches of one file, in the order
/// printed: each match of `rust-test`, and each of `python-def` whose name
/// opens with `test` and that no other function holds.
#[must_use]
pub fn tests(matches: &[Match]) -> Vec<Named<'_>> {
    let mut found = Vec::new();
    for test in matches {
        let is_test = match test.rule.as_str() {
            "python-def" => test.name.starts_with("test"),
            "rust-test" => true,
            _ => false,
        };
        if !is_test {
            continue;
        }
        let mut outer: Vec<&Match> = matches.iter().filter(|outer| around(outer, test)).collect();
        if outer.iter().any(|outer| outer.rule == "python-def") {
            continue;
        }
        outer.sort_by_key(|outer| outer.start);
        let mut names: Vec<&str> = outer.iter().map(|outer| outer.name.as_str()).collect();
        names.push(&test.name);
        found.push(Named {
            name: names.join("::"),
            found: test,
        });
    }
    found
}
