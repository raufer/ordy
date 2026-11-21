// SPDX-License-Identifier: MIT OR Apache-2.0
//! The texts that a path is read from: a string literal, what a macro is
//! given, and where the steps of a path lead. What a whole file names, from
//! what the real ast-grep printed for it, is held in the tool's
//! `tests/verify/selection/reads.rs`.

use crate::affected::follow::{Reach, walked};
use crate::affected::given::{literal, split};

/// A string literal is read plain or raw, and one with an escape is not.
///
/// Scenario: seven texts are read as a string literal: a plain one, a raw
/// one with no `#` and one with two, one between white space, a plain one
/// that holds an escape, a raw one that closes before its end, and a name.
///
/// Expected behavior:
/// - the plain one and the two raw ones give their text, and so does the
///   one between white space;
/// - the one with an escape, the one that closes early and the name give
///   none.
#[test]
fn a_string_literal_is_read_plain_or_raw_and_one_with_an_escape_is_not() {
    assert_eq!(literal(r#""a/b.txt""#).as_deref(), Some("a/b.txt"));
    assert_eq!(literal(r#"r"a\b""#).as_deref(), Some(r"a\b"));
    assert_eq!(literal(r###"r##"a"#b"##"###).as_deref(), Some(r##"a"#b"##));
    assert_eq!(literal(" \"a\"\n").as_deref(), Some("a"));
    assert_eq!(literal(r#""a\x2fb""#), None);
    assert_eq!(literal(r##"r#"a"#b"#"##), None);
    assert_eq!(literal("root"), None);
}

/// What a macro is given is split at the commas that stand in no bracket
/// and no string, and what holds a comment or a character is not read.
///
/// Scenario: texts are split: two literals and a nested call; one literal
/// with a comma after it; a literal that holds a comma, a bracket and an
/// escaped quote; a raw literal that holds a quote and a comma; a raw
/// literal of bytes that ends in a backslash; a text with a comment; a text
/// with a character; and a text whose bracket does not close.
///
/// Expected behavior:
/// - the first gives its three arguments, each trimmed, the nested call
///   whole;
/// - a comma after the last argument adds none;
/// - a comma, a bracket and a quote inside a string part nothing, and a
///   backslash escapes nothing in a raw one;
/// - the texts with a comment, a character or an open bracket give none,
///   and so does one with an argument that is empty.
#[test]
fn what_a_macro_is_given_is_split_at_its_own_commas() {
    assert_eq!(
        split(r#"env!("A", "b"), "/x" , r"y""#),
        Some(vec![r#"env!("A", "b")"#, r#""/x""#, r#"r"y""#])
    );
    assert_eq!(split(r#""a.txt","#), Some(vec![r#""a.txt""#]));
    assert_eq!(
        split(r#""a,(b\"c", "d""#),
        Some(vec![r#""a,(b\"c""#, r#""d""#])
    );
    assert_eq!(
        split(r##"r#"a",("#, "d""##),
        Some(vec![r##"r#"a",("#"##, r#""d""#])
    );
    assert_eq!(split(r#"br"a\", "b""#), Some(vec![r#"br"a\""#, r#""b""#]));
    assert_eq!(split(r#""a" /* why */, "b""#), None);
    assert_eq!(split(r#""a" // why"#), None);
    assert_eq!(split("'a', \"b\""), None);
    assert_eq!(split(r#"("a", "b""#), None);
    assert_eq!(split(r#""a", , "b""#), None);
}

/// The steps of a path lead from its folder as a path is joined, and out of
/// the repository above its top or by an absolute step.
///
/// Scenario: steps are walked from the folder `tools/xtask/src/map` and
/// from the top: up four folders and down to a file; a step that stays and
/// one that climbs; no step; one folder more than there are above; and an
/// absolute step.
///
/// Expected behavior:
/// - four `..` and a path lead to that path from the top, and `.` stays;
/// - no step leads to the folder itself, and from the top to the top, the
///   empty path;
/// - one `..` more than there are folders above leads out, and so does a
///   step that opens with `/`.
#[test]
fn the_steps_of_a_path_lead_from_its_folder_and_out_above_the_top() {
    let from = "tools/xtask/src/map";

    assert_eq!(
        walked(from, &["../../../../crates/map.toml"]),
        Reach::To("crates/map.toml".to_owned())
    );
    assert_eq!(
        walked("a/b", &["./c/../d", "e"]),
        Reach::To("a/b/d/e".to_owned())
    );
    assert_eq!(walked(from, &[]), Reach::To(from.to_owned()));
    assert_eq!(walked("", &[]), Reach::To(String::new()));
    assert_eq!(walked("a/b", &["../.."]), Reach::To(String::new()));
    assert_eq!(walked("a/b", &["../../.."]), Reach::Out);
    assert_eq!(walked("a/b", &["/etc/passwd"]), Reach::Out);
}
