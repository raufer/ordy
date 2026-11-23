// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of a template filled, of a sequence joined, and of the width that each operation fits its result to.

use super::made::{joined, set, width};
use crate::combine::Part;
use crate::cut::{Absent, At, Keep, Mark};
use crate::value::{Shape, Value, Width};

/// A template is filled hole by hole, and a template of no part is the empty text.
///
/// Scenario: at the default width, the template of a hole, the text `.` and a hole is filled with `plugins` and with `csv` or `json`; then with `plugins` and any string; and a template of no part is filled.
///
/// Expected behavior:
/// - the known holes give `plugins.csv` and `plugins.json`;
/// - the unknown hole gives the prefix `plugins.`, with no suffix;
/// - the template of no part gives exactly the empty text.
#[test]
fn a_template_is_filled_hole_by_hole_and_a_template_of_no_part_is_the_empty_text() {
    let width = Width::DEFAULT;
    let start = Value::literal("plugins", width);
    let ends = joined(&["csv", "json"], width);
    let any = Value::anything();

    let known = Value::fill(
        &[Part::Hole(&start), Part::Text("."), Part::Hole(&ends)],
        width,
    );
    let open = Value::fill(
        &[Part::Hole(&start), Part::Text("."), Part::Hole(&any)],
        width,
    );

    assert_eq!(
        known.shape(),
        Shape::Several(&set(&["plugins.csv", "plugins.json"]))
    );
    assert_eq!(
        open.shape(),
        Shape::Open {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(Value::fill(&[], width).shape(), Shape::Exact(""));
}

/// A sequence is joined with its separator between each two items, and never before the first or after the last.
///
/// Scenario: at the default width, the separator `.` joins no item, the one item `a`, and the three items `a`, `b` or `c`, and `d`; then a separator that is not known joins `a` and `d`.
///
/// Expected behavior:
/// - no item gives exactly the empty text;
/// - one item gives exactly `a`;
/// - the three items give `a.b.d` and `a.c.d`;
/// - the unknown separator gives the prefix `a` with the suffix `d`.
#[test]
fn a_sequence_is_joined_with_its_separator_between_each_two_items_alone() {
    let width = Width::DEFAULT;
    let dot = Value::literal(".", width);
    let a = Value::literal("a", width);
    let d = Value::literal("d", width);
    let middle = joined(&["b", "c"], width);

    assert_eq!(Value::joined(&dot, &[], width).shape(), Shape::Exact(""));
    assert_eq!(
        Value::joined(&dot, std::slice::from_ref(&a), width).shape(),
        Shape::Exact("a")
    );
    assert_eq!(
        Value::joined(&dot, &[a.clone(), middle, d.clone()], width).shape(),
        Shape::Several(&set(&["a.b.d", "a.c.d"]))
    );
    assert_eq!(
        Value::joined(&Value::anything(), &[a, d], width).shape(),
        Shape::Open {
            prefix: "a",
            suffix: "d"
        }
    );
}

/// Each operation that takes a width fits its result to that width, whatever width its operands were made within, and a cut keeps its operand's.
///
/// Scenario: the three strings `a.x`, `a.y` and `a.z` are joined at a width of 3 strings; that value is then joined with the value of no string, followed by the empty text, put in a template's one hole, and given as the one item of a sequence, each at a width of 2 strings; and it is cut before its first `.` and from 1 character after its start, which take no width.
///
/// Expected behavior:
/// - at 3 strings the value is the three strings;
/// - each of the four operations at 2 strings gives the prefix `a.` with no suffix;
/// - the cut before the first `.` is exactly `a`, and the cut from 1 character after the start is the three strings `.x`, `.y` and `.z`, more than the 2 of the narrower width.
#[test]
fn each_operation_fits_its_result_to_its_own_width_and_a_cut_keeps_its_operand_s() {
    let three = joined(&["a.x", "a.y", "a.z"], width(3, 40));
    let two = width(2, 40);
    let fitted = Shape::Open {
        prefix: "a.",
        suffix: "",
    };

    assert_eq!(three.shape(), Shape::Several(&set(&["a.x", "a.y", "a.z"])));
    assert_eq!(three.join(&Value::nothing(), two).shape(), fitted);
    assert_eq!(three.concat(&Value::literal("", two), two).shape(), fitted);
    assert_eq!(Value::fill(&[Part::Hole(&three)], two).shape(), fitted);
    assert_eq!(
        Value::joined(&Value::literal(".", two), std::slice::from_ref(&three), two).shape(),
        fitted
    );
    assert_eq!(
        three
            .cut(".", At::First, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Exact("a")
    );
    assert_eq!(
        three.slice(Mark::Start(1), Mark::End(0)).shape(),
        Shape::Several(&set(&[".x", ".y", ".z"]))
    );
}

/// The ends of an open operand are fitted to the length of the operation's width.
///
/// Scenario: at a length of 40 characters, four open values are made, the prefix `abcdef`, the suffix `uvwxyz`, the two of them in one value, and the prefix `abcdxx` with the suffix `yyvwxyz`; and the known string `abcd-wxyz`. Then, at a width of 1 string of 3 characters, the first is followed by the second, the third is joined with the fourth, and the third is joined with the known string on either side.
///
/// Expected behavior:
/// - the two open values in a row give the prefix `abc` with the suffix `xyz`: 3 characters of the 6 that each operand holds;
/// - the join of the two open values gives the prefix `abc` with the suffix `xyz`: 3 characters of the `abcd` and of the `vwxyz` that they share;
/// - the join with the known string, on either side, gives the prefix `abc` with the suffix `xyz`: 3 characters of the `abcd` and of the `wxyz` that they share.
#[test]
fn the_ends_of_an_open_operand_are_fitted_to_the_length_of_the_operation_s_width() {
    let long = width(1, 40);
    let open = |prefix: &str, suffix: &str| {
        let any = Value::anything();
        Value::fill(
            &[Part::Text(prefix), Part::Hole(&any), Part::Text(suffix)],
            long,
        )
    };
    let both = open("abcdef", "uvwxyz");
    let known = Value::literal("abcd-wxyz", long);
    let short = width(1, 3);
    let fitted = Shape::Open {
        prefix: "abc",
        suffix: "xyz",
    };

    assert_eq!(
        open("abcdef", "")
            .concat(&open("", "uvwxyz"), short)
            .shape(),
        fitted
    );
    assert_eq!(both.join(&open("abcdxx", "yyvwxyz"), short).shape(), fitted);
    assert_eq!(both.join(&known, short).shape(), fitted);
    assert_eq!(known.join(&both, short).shape(), fitted);
}
