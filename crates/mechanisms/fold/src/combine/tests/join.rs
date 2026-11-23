// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the join.

use super::made::{joined, set, width};
use crate::combine::Part;
use crate::value::{Shape, Value};

/// A join of as many strings as the width holds keeps each, and one string more leaves what they share.
///
/// Scenario: `plugins.csv` and `plugins.json` are joined at a width of 2 strings, in both orders, and then joined with `plugins.toml`; and `a.x.py` is joined with `a.y.py` at a width of 1.
///
/// Expected behavior:
/// - at 2 strings the two are several, `plugins.csv` before `plugins.json`, in either order of joining;
/// - the third string leaves the prefix `plugins.` and no suffix;
/// - at 1 string, `a.x.py` and `a.y.py` leave the prefix `a.` with the suffix `.py`.
#[test]
fn a_join_at_the_width_keeps_each_string_and_one_string_more_leaves_what_they_share() {
    let two = width(2, 40);
    let csv = Value::literal("plugins.csv", two);
    let json = Value::literal("plugins.json", two);

    let both = csv.join(&json, two);
    let more = both.join(&Value::literal("plugins.toml", two), two);
    let ends = joined(&["a.x.py", "a.y.py"], width(1, 40));

    assert_eq!(
        both.shape(),
        Shape::Several(&set(&["plugins.csv", "plugins.json"]))
    );
    assert_eq!(json.join(&csv, two), both);
    assert_eq!(
        more.shape(),
        Shape::Open {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(
        ends.shape(),
        Shape::Open {
            prefix: "a.",
            suffix: ".py"
        }
    );
}

/// A join past the width keeps an end that its strings share even where the two ends share characters of a string.
///
/// Scenario: `aba` and `ababa`, which each start and end with `aba`, are joined at a width of 1 string.
///
/// Expected behavior:
/// - the join is the prefix `aba` with the suffix `aba`;
/// - it admits `aba` and `ababa`, the two strings joined.
#[test]
fn a_join_past_the_width_keeps_two_ends_that_share_characters_of_a_string() {
    let join = joined(&["aba", "ababa"], width(1, 40));

    assert_eq!(
        join.shape(),
        Shape::Open {
            prefix: "aba",
            suffix: "aba"
        }
    );
    assert!(join.admits("aba") && join.admits("ababa"));
}

/// A join of strings that share no end is anything, and the value of no string changes no join.
///
/// Scenario: at a width of 1 string, `csv` is joined with `json`, the value of no string with `csv`, and `csv` with the value of any string.
///
/// Expected behavior:
/// - `csv` joined with `json` is anything;
/// - the value of no string joined with `csv`, on either side, is exactly `csv`;
/// - `csv` joined with the value of any string is the value of any string.
#[test]
fn a_join_of_strings_that_share_no_end_is_anything_and_nothing_changes_no_join() {
    let one = width(1, 40);
    let csv = Value::literal("csv", one);

    assert_eq!(
        csv.join(&Value::literal("json", one), one).shape(),
        Shape::Anything
    );
    assert_eq!(Value::nothing().join(&csv, one), csv);
    assert_eq!(csv.join(&Value::nothing(), one), csv);
    assert_eq!(csv.join(&Value::anything(), one), Value::anything());
}

/// A join with an open value keeps the start and the end that the open value and every known string share.
///
/// Scenario: the prefix `a.b` with the suffix `.py` is joined with the known string `a.c.py`, and with the prefix `a.d` with the suffix `x.py`, at a width of 4 strings.
///
/// Expected behavior:
/// - with the known string, on either side, the join is the prefix `a.` with the suffix `.py`;
/// - with the other open value the join is the prefix `a.` with the suffix `.py`.
#[test]
fn a_join_with_an_open_value_keeps_the_ends_that_both_share() {
    let width = width(4, 40);
    let open = Value::fill(
        &[
            Part::Text("a.b"),
            Part::Hole(&Value::anything()),
            Part::Text(".py"),
        ],
        width,
    );
    let other = Value::fill(
        &[
            Part::Text("a.d"),
            Part::Hole(&Value::anything()),
            Part::Text("x.py"),
        ],
        width,
    );
    let known = Value::literal("a.c.py", width);

    assert_eq!(
        open.join(&known, width).shape(),
        Shape::Open {
            prefix: "a.",
            suffix: ".py"
        }
    );
    assert_eq!(known.join(&open, width), open.join(&known, width));
    assert_eq!(
        open.join(&other, width).shape(),
        Shape::Open {
            prefix: "a.",
            suffix: ".py"
        }
    );
}
