// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Mark, above, opening, sign};

mod stands;

const RUST: &str = "use a::b;\n\n// perch: ignore[TEST-005.outcomes] -- the list names the guard on the count\n/// One sentence.\n///\n/// Scenario: given.\n#[test]\nfn first() {}\n\n// perch: ignore[TEST-005.outcomes]\n#[test]\nfn second() {}\n\n// perch: ignore[LAYER-API] -- far above\n\n#[test]\nfn third() {}\n";

const PYTHON: &str = "# The licence line of a file.\n# perch: ignore[LANG-001.python] -- a word of the upstream library\n\"\"\"A file.\"\"\"\n\n# perch: ignore[TEST-005.outcomes] --   the body asserts through a helper  \n@decorated\ndef test_one() -> None:\n    pass\n";

/// A dismissal above a unit is read with its rule and its reason.
///
/// Scenario: a Rust text holds a dismissal with a reason on line 3,
/// above the doc comment and the attribute of the unit on line 8; a
/// Python text holds one on line 5, above a decorator and the unit on
/// line 7, with spaces around its reason.
///
/// Expected behavior:
/// - the Rust unit has one dismissal, of `TEST-005.outcomes`, on line 3,
///   with its reason;
/// - the Python unit has one, on line 5, its reason without the spaces
///   around it.
#[test]
fn a_dismissal_above_a_unit_is_read_with_its_rule_and_its_reason() {
    assert_eq!(
        above(RUST, 8),
        [Mark {
            rule: "TEST-005.outcomes".to_owned(),
            reason: Some("the list names the guard on the count".to_owned()),
            line: 3,
        }]
    );
    assert_eq!(
        above(PYTHON, 7),
        [Mark {
            rule: "TEST-005.outcomes".to_owned(),
            reason: Some("the body asserts through a helper".to_owned()),
            line: 5,
        }]
    );
}

/// A dismissal with no reason is read as one that gives none.
///
/// Scenario: the Rust text holds `// perch: ignore[TEST-005.outcomes]`
/// alone on line 10, above the unit on line 12.
///
/// Expected behavior:
/// - the unit has one dismissal, on line 10, with no reason.
#[test]
fn a_dismissal_with_no_reason_is_read_as_one_that_gives_none() {
    assert_eq!(
        above(RUST, 12),
        [Mark {
            rule: "TEST-005.outcomes".to_owned(),
            reason: None,
            line: 10,
        }]
    );
}

/// A blank line ends what stands above a unit.
///
/// Scenario: the Rust text holds a dismissal on line 14, a blank line,
/// and then the unit on line 17 under its attribute; the unit on line 1
/// has no line above it.
///
/// Expected behavior:
/// - the unit on line 17 has no dismissal;
/// - the unit on line 1 has none.
#[test]
fn a_blank_line_ends_what_stands_above_a_unit() {
    assert_eq!(above(RUST, 17), []);
    assert_eq!(above(RUST, 1), []);
}

/// A file's dismissals are those among the comment lines that open it.
///
/// Scenario: the Python text opens with its licence line and a
/// dismissal on line 2, and holds another after its docstring and a blank
/// line; the Rust text opens with a line of code.
///
/// Expected behavior:
/// - the Python file has one dismissal, of `LANG-001.python`, on line 2;
/// - the Rust file has none.
#[test]
fn a_file_s_dismissals_are_those_among_the_comment_lines_that_open_it() {
    assert_eq!(
        opening(PYTHON),
        [Mark {
            rule: "LANG-001.python".to_owned(),
            reason: Some("a word of the upstream library".to_owned()),
            line: 2,
        }]
    );
    assert_eq!(opening(RUST), []);
}

/// The comment sign is `#` in Python and `//` in any other file.
///
/// Scenario: the sign is asked for a Python path, a Rust path and a
/// path with no extension.
///
/// Expected behavior:
/// - `python/tests/test_version.py` gives `#`;
/// - `src/lib.rs` and `Makefile` give `//`.
#[test]
fn the_comment_sign_is_a_hash_in_python_and_two_slashes_elsewhere() {
    assert_eq!(sign("python/tests/test_version.py"), "#");
    assert_eq!(sign("src/lib.rs"), "//");
    assert_eq!(sign("Makefile"), "//");
}
