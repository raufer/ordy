// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the sample of `cases/selection/reads-sample.txt` names in its doc
//! tests, and which files are asked for the lines of their docs.

use xtask::affected::follow::{Reach, Unfollowed};
use xtask::stages::source::doctest::spells_a_read;

use super::sample::{names, over};

/// Followed nowhere: a doc test that reads.
const DOC: Reach = Reach::Unfollowed(Unfollowed::DocTest);

/// In a doc test, a call of `include_str!` or `include_bytes!`, the name
/// `CARGO_MANIFEST_DIR`, and a `use` that renames a followed macro are
/// each a read that is followed nowhere.
///
/// Scenario: lines 108 to 121 of the sample are one doc of two fences. The
/// first, which rustdoc compiles, holds `include_str!` given `concat!` of
/// the crate's folder, on one line; `include_bytes!` of a literal;
/// `use core::include_str as text;`; `env!` of another variable; and
/// `env!` of the crate's folder. The second is a `text` fence that holds
/// `include_str!`.
///
/// Expected behavior:
/// - four lines of the compiled fence are each followed nowhere, once, at
///   lines 111, 112, 113 and 115;
/// - `env!` of another variable names nothing, and neither does the fence
///   that rustdoc does not compile.
#[test]
fn in_a_doc_test_a_read_is_followed_nowhere() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 108, 121, &[]),
        [(111, DOC), (112, DOC), (113, DOC), (115, DOC)]
    );
}

/// The lines of a file's docs are asked for only where a doc line spells a
/// read.
///
/// Scenario: seven texts of two lines each: a doc line that spells
/// `include_str`, one that spells `include_bytes`, one that spells
/// `CARGO_MANIFEST_DIR` alone, an inner doc line that renames `option_env`
/// and one that renames `concat`; a doc line of prose; and a line of code
/// that spells `include_str!` under a doc line of prose.
///
/// Expected behavior:
/// - each of the first five spells a read;
/// - the prose does not, and neither does the code: what stands in no doc
///   line is no doc test's.
#[test]
fn the_docs_of_a_file_are_read_only_where_a_doc_line_spells_a_read() {
    let spells = |line: &str| spells_a_read(&format!("{line}\nfn item() {{}}\n"));

    assert!(spells("/// let text = include_str!(\"a.txt\");"));
    assert!(spells("    /// let bytes = include_bytes!(\"a.bin\");"));
    assert!(spells("/// let dir = folder(\"CARGO_MANIFEST_DIR\");"));
    assert!(spells("//! use core::option_env as var;"));
    assert!(spells("/// use core::concat as glue;"));
    assert!(!spells(
        "/// Says what the item holds, as the tree holds it."
    ));
    assert!(!spells_a_read(
        "/// Says what the item holds.\nconst TEXT: &str = include_str!(\"a.txt\");\n"
    ));
}

/// In a doc test, a variable of the build that is not plainly another is
/// taken for the crate's folder.
///
/// Scenario: lines 150 to 160 of the sample are one doc whose fence, which
/// rustdoc compiles, holds: `env!` of the folder's name with one letter
/// spelt by an escape; `option_env!` of the name built by `concat!`;
/// `env!` of another variable with a message; `env!` of another variable
/// as a raw string; `option_env!` of another variable, with white space
/// and in square brackets; and a name `env` compared by `!=`.
///
/// Expected behavior:
/// - the escape, the `concat!` and the raw string are each followed
///   nowhere, at lines 153, 154 and 156: none is one plain string literal
///   with no escape;
/// - the two that plainly name another variable name nothing, and neither
///   does the comparison, which calls no macro.
#[test]
fn in_a_doc_test_a_variable_that_is_not_plainly_another_is_taken_for_the_folder() {
    let found = names("crates/a/src/deep/reads.rs", "crates/a");

    assert_eq!(
        over(&found, 150, 160, &[]),
        [(153, DOC), (154, DOC), (156, DOC)]
    );
}
