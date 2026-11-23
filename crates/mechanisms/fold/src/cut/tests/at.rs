// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the cut at a separator.

use std::collections::BTreeSet;

use super::made::{WIDTH, exact, open};
use crate::cut::{Absent, At, Keep};
use crate::value::Shape;

/// A known string is cut at the first or the last occurrence of the separator, and either side is kept.
///
/// Scenario: `a.b.c` is cut at `.`, at the first and at the last occurrence, keeping the text before and the text after.
///
/// Expected behavior:
/// - before the first occurrence is `a`, and after it `b.c`;
/// - before the last occurrence is `a.b`, and after it `c`.
#[test]
fn a_known_string_is_cut_at_the_first_or_the_last_occurrence_and_either_side_is_kept() {
    let value = exact("a.b.c");

    assert_eq!(
        value
            .cut(".", At::First, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Exact("a")
    );
    assert_eq!(
        value
            .cut(".", At::First, Keep::After, Absent::Whole)
            .shape(),
        Shape::Exact("b.c")
    );
    assert_eq!(
        value
            .cut(".", At::Last, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Exact("a.b")
    );
    assert_eq!(
        value.cut(".", At::Last, Keep::After, Absent::Whole).shape(),
        Shape::Exact("c")
    );
}

/// A string that does not hold the separator gives the whole text or the empty one, as the caller says.
///
/// Scenario: the two strings `abc`, which holds no `.`, and `a.c` are cut at the first `.`, keeping the text before, once with the whole text for an absent separator and once with the empty text; and `abc` alone is cut at the last `.`, keeping the text after.
///
/// Expected behavior:
/// - with the whole text, the two strings give `a` and `abc`;
/// - with the empty text, they give the empty text and `a`;
/// - `abc` cut at the last occurrence gives `abc` with the whole text, and the empty text with the empty one.
#[test]
fn a_string_without_the_separator_gives_the_whole_text_or_the_empty_one_as_the_caller_says() {
    let two = exact("abc").join(&exact("a.c"), WIDTH);
    let whole = BTreeSet::from(["a".to_owned(), "abc".to_owned()]);
    let empty = BTreeSet::from([String::new(), "a".to_owned()]);

    assert_eq!(
        two.cut(".", At::First, Keep::Before, Absent::Whole).shape(),
        Shape::Several(&whole)
    );
    assert_eq!(
        two.cut(".", At::First, Keep::Before, Absent::Empty).shape(),
        Shape::Several(&empty)
    );
    assert_eq!(
        exact("abc")
            .cut(".", At::Last, Keep::After, Absent::Whole)
            .shape(),
        Shape::Exact("abc")
    );
    assert_eq!(
        exact("abc")
            .cut(".", At::Last, Keep::After, Absent::Empty)
            .shape(),
        Shape::Exact("")
    );
}

/// The empty separator occurs first before a text's first character, and last after its last.
///
/// Scenario: `ab` is cut at the empty separator, at its first and at its last occurrence, keeping each side, with the empty text for an absent separator.
///
/// Expected behavior:
/// - at the first occurrence, before is the empty text and after is `ab`;
/// - at the last occurrence, before is `ab` and after is the empty text.
#[test]
fn the_empty_separator_occurs_first_before_the_first_character_and_last_after_the_last() {
    let value = exact("ab");

    assert_eq!(
        value
            .cut("", At::First, Keep::Before, Absent::Empty)
            .shape(),
        Shape::Exact("")
    );
    assert_eq!(
        value.cut("", At::First, Keep::After, Absent::Empty).shape(),
        Shape::Exact("ab")
    );
    assert_eq!(
        value.cut("", At::Last, Keep::Before, Absent::Empty).shape(),
        Shape::Exact("ab")
    );
    assert_eq!(
        value.cut("", At::Last, Keep::After, Absent::Empty).shape(),
        Shape::Exact("")
    );
}

/// An open value whose end holds the separator is cut there exactly.
///
/// Scenario: the prefix `lib.a.` is cut at its first `.`, and the suffix `.tar.gz` at its last `.`, each keeping the text before and the text after.
///
/// Expected behavior:
/// - before the first `.` of the prefix is exactly `lib`;
/// - after it is the prefix `a.`, with no suffix;
/// - after the last `.` of the suffix is exactly `gz`;
/// - before it is open, with no prefix and the suffix `.tar`.
#[test]
fn an_open_value_whose_end_holds_the_separator_is_cut_there_exactly() {
    let started = open("lib.a.", "");
    let ended = open("", ".tar.gz");

    assert_eq!(
        started
            .cut(".", At::First, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Exact("lib")
    );
    assert_eq!(
        started
            .cut(".", At::First, Keep::After, Absent::Whole)
            .shape(),
        Shape::Open {
            prefix: "a.",
            suffix: ""
        }
    );
    assert_eq!(
        ended.cut(".", At::Last, Keep::After, Absent::Whole).shape(),
        Shape::Exact("gz")
    );
    assert_eq!(
        ended
            .cut(".", At::Last, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Open {
            prefix: "",
            suffix: ".tar"
        }
    );
}

/// A cut within the prefix keeps of the suffix only what every string is sure to keep.
///
/// Scenario: the open value with the prefix `a.b` and the suffix `b`, which admits `a.b` itself, and the one with the prefix `a.` and the suffix `.x`, which admits `a.x`, are each cut at the first `.`, keeping the text after.
///
/// Expected behavior:
/// - the first gives the prefix `b` with the suffix `b`, which admits `b`, what `a.b` gives;
/// - the second gives the suffix `x` with no prefix, what follows the separator in the suffix `.x`, and admits `x`, what `a.x` gives.
#[test]
fn a_cut_within_the_prefix_keeps_of_the_suffix_only_what_every_string_keeps() {
    let shared = open("a.b", "b").cut(".", At::First, Keep::After, Absent::Whole);
    let met = open("a.", ".x").cut(".", At::First, Keep::After, Absent::Whole);

    assert_eq!(
        shared.shape(),
        Shape::Open {
            prefix: "b",
            suffix: "b"
        }
    );
    assert!(shared.admits("b"));
    assert_eq!(
        met.shape(),
        Shape::Open {
            prefix: "",
            suffix: "x"
        }
    );
    assert!(met.admits("x"));
}

/// An open value whose end does not hold the separator keeps, on the side towards that end, what no occurrence can reach.
///
/// Scenario: the prefix `ab:` is cut at the first `::`, of 2 characters, and at the first `.`, keeping the text before; then keeping the text after; then, with the empty text for an absent separator, keeping the text before, once with no suffix and once with the suffix `::z`.
///
/// Expected behavior:
/// - before `::` is the prefix `ab`, since an occurrence may start at the prefix's last character;
/// - before `.` is the prefix `ab:`, the whole of it;
/// - after `::` is anything;
/// - with the empty text for an absent separator and no suffix, before `::` is anything, since a string without it gives the empty text;
/// - with the suffix `::z`, which leaves no string without the separator, before `::` is the prefix `ab` again.
#[test]
fn an_open_value_whose_end_does_not_hold_the_separator_keeps_what_no_occurrence_can_reach() {
    let value = open("ab:", "");

    assert_eq!(
        value
            .cut("::", At::First, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Open {
            prefix: "ab",
            suffix: ""
        }
    );
    assert_eq!(
        value
            .cut(".", At::First, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Open {
            prefix: "ab:",
            suffix: ""
        }
    );
    assert_eq!(
        value
            .cut("::", At::First, Keep::After, Absent::Whole)
            .shape(),
        Shape::Anything
    );
    assert_eq!(
        value
            .cut("::", At::First, Keep::Before, Absent::Empty)
            .shape(),
        Shape::Anything
    );
    assert_eq!(
        open("ab:", "::z")
            .cut("::", At::First, Keep::Before, Absent::Empty)
            .shape(),
        Shape::Open {
            prefix: "ab",
            suffix: ""
        }
    );
}

/// The far side of a cut keeps what stands past the separator in the far end.
///
/// Scenario: the last separator of a string stands at or after the last one of its prefix, and the first at or before the first one of its suffix. The prefixes `pkg.` and `a.b.` are each cut before the last `.`; the suffix `.tar.gz` is cut after the first `.`; the prefix `a.b` with the suffix `.c.d` is cut after the first `.`; and the prefix `pkg`, which holds no `.`, is cut before the last `.`.
///
/// Expected behavior:
/// - before the last `.`, `pkg.` gives the prefix `pkg`, and `a.b.` the prefix `a.b`: what stands before the prefix's last separator;
/// - after the first `.`, `.tar.gz` gives the suffix `tar.gz` with no prefix: what follows the suffix's first separator;
/// - after the first `.`, `a.b` with `.c.d` gives the prefix `b` with the suffix `c.d`;
/// - before the last `.`, `pkg` gives anything.
#[test]
fn the_far_side_of_a_cut_keeps_what_stands_past_the_separator_in_the_far_end() {
    let before = |prefix: &str| open(prefix, "").cut(".", At::Last, Keep::Before, Absent::Whole);
    let after = |prefix: &str, suffix: &str| {
        open(prefix, suffix).cut(".", At::First, Keep::After, Absent::Whole)
    };

    assert_eq!(
        before("pkg.").shape(),
        Shape::Open {
            prefix: "pkg",
            suffix: ""
        }
    );
    assert_eq!(
        before("a.b.").shape(),
        Shape::Open {
            prefix: "a.b",
            suffix: ""
        }
    );
    assert_eq!(
        after("", ".tar.gz").shape(),
        Shape::Open {
            prefix: "",
            suffix: "tar.gz"
        }
    );
    assert_eq!(
        after("a.b", ".c.d").shape(),
        Shape::Open {
            prefix: "b",
            suffix: "c.d"
        }
    );
    assert_eq!(before("pkg").shape(), Shape::Anything);
}
