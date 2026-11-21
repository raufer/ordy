// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every test has an oracle (`TEST-017`): a test function that asserts
//! nothing cannot fail for what it checks, and is a finding at its line.
//!
//! Which functions are tests is said in [`crate::syntax::test`]. **An
//! oracle** is what a test asserts with, anywhere in the function:
//!
//! - in Rust, `#[should_panic]`, and the `debug_` forms of the standard
//!   library's assertions ([`crate::syntax::rust::ORACLE`]);
//! - in Python, an `assert` statement, and a call of `raises` or of
//!   `warns`, named alone or as an attribute, such as `pytest.raises`
//!   ([`crate::syntax::python::ORACLE`]);
//! - in both, a call of a function, and in Rust of a macro, whose name
//!   opens with `assert`, named alone, by its path or as a method, such as
//!   `assert_eq!(…)`, `assert_each_is_found(…)`, a library's or the crate's
//!   own `assert_…!(…)`, and `self.assertEqual(…)`: a helper that asserts
//!   says so in its name.
//!
//! An oracle counts wherever it stands in the test, a function written
//! inside the test's body among the places: an assertion there, or a
//! `#[should_panic]` on it, is taken for the test's own.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: an assertion that a function called by the test makes, so a
//! test that asserts only through a helper of another name is a finding
//! until the helper's name opens with `assert` or the test holds an
//! assertion of its own; whether a function or a macro so named asserts
//! anything, which review holds; an assertion written among another macro's
//! arguments, which are not parsed; a test that fails by a panic alone, as
//! by `unwrap` or `?`; whether an assertion can fail, or checks what the
//! test is named for; and a test that a macro makes.
//!
//! A finding of this lint is mended and never listed in `known.toml`.

use crate::finding::Finding;
use crate::syntax::found::Match;
use crate::syntax::test;

/// The id of a test that asserts nothing.
pub const LINT: &str = "TEST-017";

/// Returns a finding for each test of the file at `path` that holds no
/// oracle, from the matches of the file.
#[must_use]
pub fn findings(path: &str, matches: &[Match]) -> Vec<Finding> {
    test::tests(matches)
        .iter()
        .filter(|test| {
            !matches
                .iter()
                .any(|oracle| oracle.is("oracle") && test.found.holds(oracle.start, oracle.end))
        })
        .map(|test| {
            Finding::new(
                LINT,
                path,
                test.found.line,
                &format!(
                    "The test `{}` asserts nothing: it holds no oracle.",
                    test.name
                ),
                "Give the test an assertion of what it expects, or remove the test.",
            )
        })
        .collect()
}
