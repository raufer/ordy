// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of how a value is cut: at a separator, and between two places.

use std::collections::BTreeSet;

use super::{Absent, At, Edge, Keep};
use crate::value::{Kind, Value, Width};

/// The width of these tests: wide enough that no value here passes it.
const WIDTH: Width = Width::new(8, 40);

/// Returns the value of exactly `text`.
fn exact(text: &str) -> Value {
    Value::literal(text, WIDTH)
}

/// Returns the open value of every string that starts with `prefix` and ends with `suffix`.
fn open(prefix: &str, suffix: &str) -> Value {
    exact(prefix)
        .concat(&Value::anything(), WIDTH)
        .concat(&exact(suffix), WIDTH)
}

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
            .kind(),
        Kind::Exact("a")
    );
    assert_eq!(
        value.cut(".", At::First, Keep::After, Absent::Whole).kind(),
        Kind::Exact("b.c")
    );
    assert_eq!(
        value.cut(".", At::Last, Keep::Before, Absent::Whole).kind(),
        Kind::Exact("a.b")
    );
    assert_eq!(
        value.cut(".", At::Last, Keep::After, Absent::Whole).kind(),
        Kind::Exact("c")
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
        two.cut(".", At::First, Keep::Before, Absent::Whole).kind(),
        Kind::Several(&whole)
    );
    assert_eq!(
        two.cut(".", At::First, Keep::Before, Absent::Empty).kind(),
        Kind::Several(&empty)
    );
    assert_eq!(
        exact("abc")
            .cut(".", At::Last, Keep::After, Absent::Whole)
            .kind(),
        Kind::Exact("abc")
    );
    assert_eq!(
        exact("abc")
            .cut(".", At::Last, Keep::After, Absent::Empty)
            .kind(),
        Kind::Exact("")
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
        value.cut("", At::First, Keep::Before, Absent::Empty).kind(),
        Kind::Exact("")
    );
    assert_eq!(
        value.cut("", At::First, Keep::After, Absent::Empty).kind(),
        Kind::Exact("ab")
    );
    assert_eq!(
        value.cut("", At::Last, Keep::Before, Absent::Empty).kind(),
        Kind::Exact("ab")
    );
    assert_eq!(
        value.cut("", At::Last, Keep::After, Absent::Empty).kind(),
        Kind::Exact("")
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
/// - before it is anything, with the suffix `.tar`.
#[test]
fn an_open_value_whose_end_holds_the_separator_is_cut_there_exactly() {
    let started = open("lib.a.", "");
    let ended = open("", ".tar.gz");

    assert_eq!(
        started
            .cut(".", At::First, Keep::Before, Absent::Whole)
            .kind(),
        Kind::Exact("lib")
    );
    assert_eq!(
        started
            .cut(".", At::First, Keep::After, Absent::Whole)
            .kind(),
        Kind::Prefix {
            prefix: "a.",
            suffix: ""
        }
    );
    assert_eq!(
        ended.cut(".", At::Last, Keep::After, Absent::Whole).kind(),
        Kind::Exact("gz")
    );
    assert_eq!(
        ended.cut(".", At::Last, Keep::Before, Absent::Whole).kind(),
        Kind::Anything { suffix: ".tar" }
    );
}

/// A cut within the prefix keeps of the suffix only what every string is sure to keep.
///
/// Scenario: the open value with the prefix `a.b` and the suffix `b`, which admits `a.b` itself, and the one with the prefix `a.` and the suffix `.x`, which admits `a.x`, are each cut at the first `.`, keeping the text after.
///
/// Expected behavior:
/// - the first gives the prefix `b` with the suffix `b`, which admits `b`, what `a.b` gives;
/// - the second gives anything with no suffix, which admits `x`, what `a.x` gives.
#[test]
fn a_cut_within_the_prefix_keeps_of_the_suffix_only_what_every_string_keeps() {
    let shared = open("a.b", "b").cut(".", At::First, Keep::After, Absent::Whole);
    let met = open("a.", ".x").cut(".", At::First, Keep::After, Absent::Whole);

    assert_eq!(
        shared.kind(),
        Kind::Prefix {
            prefix: "b",
            suffix: "b"
        }
    );
    assert!(shared.admits("b"));
    assert_eq!(met.kind(), Kind::Anything { suffix: "" });
    assert!(met.admits("x"));
}

/// An open value whose end does not hold the separator keeps, on the side towards that end, what no occurrence can reach.
///
/// Scenario: the prefix `ab:` is cut at the first `::`, of 2 characters, and at the first `.`, keeping the text before; then keeping the text after; then, with the empty text for an absent separator, keeping the text before, once with no suffix and once with the suffix `::z`.
///
/// Expected behavior:
/// - before `::` is the prefix `ab`, since an occurrence may start at the prefix's last character;
/// - before `.` is the prefix `ab:`, the whole of it;
/// - after `::` is anything, with no suffix;
/// - with the empty text for an absent separator and no suffix, before `::` is anything, since a string without it gives the empty text;
/// - with the suffix `::z`, which leaves no string without the separator, before `::` is the prefix `ab` again.
#[test]
fn an_open_value_whose_end_does_not_hold_the_separator_keeps_what_no_occurrence_can_reach() {
    let value = open("ab:", "");

    assert_eq!(
        value
            .cut("::", At::First, Keep::Before, Absent::Whole)
            .kind(),
        Kind::Prefix {
            prefix: "ab",
            suffix: ""
        }
    );
    assert_eq!(
        value
            .cut(".", At::First, Keep::Before, Absent::Whole)
            .kind(),
        Kind::Prefix {
            prefix: "ab:",
            suffix: ""
        }
    );
    assert_eq!(
        value
            .cut("::", At::First, Keep::After, Absent::Whole)
            .kind(),
        Kind::Anything { suffix: "" }
    );
    assert_eq!(
        value
            .cut("::", At::First, Keep::Before, Absent::Empty)
            .kind(),
        Kind::Anything { suffix: "" }
    );
    assert_eq!(
        open("ab:", "::z")
            .cut("::", At::First, Keep::Before, Absent::Empty)
            .kind(),
        Kind::Prefix {
            prefix: "ab",
            suffix: ""
        }
    );
}

/// A known string is cut between two places, each counted from the start or from the end, and a place past an end is that end.
///
/// Scenario: `abcdef`, of 6 characters, is cut between each pair of places of the four forms, and between places past its ends.
///
/// Expected behavior:
/// - from 1 after the start to 4 after the start is `bcd`;
/// - from the start to 1 before the end is `abcde`;
/// - from 2 after the start to the end is `cdef`;
/// - from 2 before the end to the end is `ef`;
/// - from 4 before the end to 1 before the end is `cde`;
/// - from 2 before the end to 5 after the start is `e`;
/// - from 4 after the start to 2 after the start is the empty text;
/// - from 10 after the start to the end is the empty text, and from 10 before the end to 10 after the start is `abcdef`.
#[test]
fn a_known_string_is_cut_between_two_places_counted_from_either_end() {
    let value = exact("abcdef");

    assert_eq!(
        value.slice(Edge::Start(1), Edge::Start(4)).kind(),
        Kind::Exact("bcd")
    );
    assert_eq!(
        value.slice(Edge::Start(0), Edge::End(1)).kind(),
        Kind::Exact("abcde")
    );
    assert_eq!(
        value.slice(Edge::Start(2), Edge::End(0)).kind(),
        Kind::Exact("cdef")
    );
    assert_eq!(
        value.slice(Edge::End(2), Edge::End(0)).kind(),
        Kind::Exact("ef")
    );
    assert_eq!(
        value.slice(Edge::End(4), Edge::End(1)).kind(),
        Kind::Exact("cde")
    );
    assert_eq!(
        value.slice(Edge::End(2), Edge::Start(5)).kind(),
        Kind::Exact("e")
    );
    assert_eq!(
        value.slice(Edge::Start(4), Edge::Start(2)).kind(),
        Kind::Exact("")
    );
    assert_eq!(
        value.slice(Edge::Start(10), Edge::End(0)).kind(),
        Kind::Exact("")
    );
    assert_eq!(
        value.slice(Edge::End(10), Edge::Start(10)).kind(),
        Kind::Exact("abcdef")
    );
}

/// A cut from the start of an open value is one known string as far as its prefix reaches, and the prefix one character past it.
///
/// Scenario: the prefix `plugins.`, of 8 characters, is cut from the start to 3, to 8 and to 9 characters after the start; and from 2 and from 9 characters after the start to the end.
///
/// Expected behavior:
/// - to 3 characters it is exactly `plu`;
/// - to 8 characters it is exactly `plugins.`;
/// - to 9 characters it is the prefix `plugins.`, with no suffix;
/// - from 2 characters it is the prefix `ugins.`, with no suffix;
/// - from 9 characters it is anything, with no suffix;
/// - the open value with the prefix `ab` and the suffix `yz`, cut to 3 characters, is the prefix `ab` with no suffix, since a string cut short ends in a way that is not known.
#[test]
fn a_cut_from_the_start_of_an_open_value_is_exact_as_far_as_its_prefix_reaches() {
    let value = open("plugins.", "");
    let whole = Edge::End(0);

    assert_eq!(
        value.slice(Edge::Start(0), Edge::Start(3)).kind(),
        Kind::Exact("plu")
    );
    assert_eq!(
        value.slice(Edge::Start(0), Edge::Start(8)).kind(),
        Kind::Exact("plugins.")
    );
    assert_eq!(
        value.slice(Edge::Start(0), Edge::Start(9)).kind(),
        Kind::Prefix {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(
        value.slice(Edge::Start(2), whole).kind(),
        Kind::Prefix {
            prefix: "ugins.",
            suffix: ""
        }
    );
    assert_eq!(
        value.slice(Edge::Start(9), whole).kind(),
        Kind::Anything { suffix: "" }
    );
    assert_eq!(
        open("ab", "yz")
            .slice(Edge::Start(0), Edge::Start(3))
            .kind(),
        Kind::Prefix {
            prefix: "ab",
            suffix: ""
        }
    );
}

/// A cut from the end of an open value is one known string as far as its suffix reaches, and the suffix one character past it.
///
/// Scenario: the suffix `.py`, of 3 characters, is cut from 2, from 3 and from 4 characters before the end to the end; from the start to 1 before the end; and from 2 before the end to 5 after the start.
///
/// Expected behavior:
/// - from 2 before the end it is exactly `py`;
/// - from 3 before the end it is exactly `.py`;
/// - from 4 before the end it is anything, with the suffix `.py`;
/// - to 1 before the end it is anything, with the suffix `.p`;
/// - from a place counted from the end to one counted from the start it is anything, with no suffix.
#[test]
fn a_cut_from_the_end_of_an_open_value_is_exact_as_far_as_its_suffix_reaches() {
    let value = open("", ".py");
    let whole = Edge::End(0);

    assert_eq!(value.slice(Edge::End(2), whole).kind(), Kind::Exact("py"));
    assert_eq!(value.slice(Edge::End(3), whole).kind(), Kind::Exact(".py"));
    assert_eq!(
        value.slice(Edge::End(4), whole).kind(),
        Kind::Anything { suffix: ".py" }
    );
    assert_eq!(
        value.slice(Edge::Start(0), Edge::End(1)).kind(),
        Kind::Anything { suffix: ".p" }
    );
    assert_eq!(
        value.slice(Edge::End(2), Edge::Start(5)).kind(),
        Kind::Anything { suffix: "" }
    );
}

/// A cut of an open value's start keeps of its suffix only what every string is sure to keep.
///
/// Scenario: the open value with the prefix `ab` and the suffix `b`, which admits `ab` itself, is cut from 1 and from 2 characters after the start to the end.
///
/// Expected behavior:
/// - from 1 character it is the prefix `b` with the suffix `b`, which admits `b`, what `ab` gives;
/// - from 2 characters it is anything with no suffix, which admits the empty text, what `ab` gives.
#[test]
fn a_cut_of_an_open_value_s_start_keeps_of_its_suffix_only_what_every_string_keeps() {
    let value = open("ab", "b");

    let one = value.slice(Edge::Start(1), Edge::End(0));
    let two = value.slice(Edge::Start(2), Edge::End(0));

    assert_eq!(
        one.kind(),
        Kind::Prefix {
            prefix: "b",
            suffix: "b"
        }
    );
    assert!(one.admits("b"));
    assert_eq!(two.kind(), Kind::Anything { suffix: "" });
    assert!(two.admits(""));
}
