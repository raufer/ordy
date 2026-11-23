// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the cut between two marks.

use super::made::{exact, open};
use crate::cut::Mark;
use crate::value::Shape;

/// A known string is cut between two marks, each counted from the start or from the end, and a mark past an end is that end.
///
/// Scenario: `abcdef`, of 6 characters, is cut between each pair of marks of the four forms, and between marks past its ends.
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
fn a_known_string_is_cut_between_two_marks_counted_from_either_end() {
    let value = exact("abcdef");

    assert_eq!(
        value.slice(Mark::Start(1), Mark::Start(4)).shape(),
        Shape::Exact("bcd")
    );
    assert_eq!(
        value.slice(Mark::Start(0), Mark::End(1)).shape(),
        Shape::Exact("abcde")
    );
    assert_eq!(
        value.slice(Mark::Start(2), Mark::End(0)).shape(),
        Shape::Exact("cdef")
    );
    assert_eq!(
        value.slice(Mark::End(2), Mark::End(0)).shape(),
        Shape::Exact("ef")
    );
    assert_eq!(
        value.slice(Mark::End(4), Mark::End(1)).shape(),
        Shape::Exact("cde")
    );
    assert_eq!(
        value.slice(Mark::End(2), Mark::Start(5)).shape(),
        Shape::Exact("e")
    );
    assert_eq!(
        value.slice(Mark::Start(4), Mark::Start(2)).shape(),
        Shape::Exact("")
    );
    assert_eq!(
        value.slice(Mark::Start(10), Mark::End(0)).shape(),
        Shape::Exact("")
    );
    assert_eq!(
        value.slice(Mark::End(10), Mark::Start(10)).shape(),
        Shape::Exact("abcdef")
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
/// - from 9 characters it is anything;
/// - the open value with the prefix `ab` and the suffix `yz`, cut to 3 characters, is the prefix `ab` with no suffix, since a string cut short ends in a way that is not known.
#[test]
fn a_cut_from_the_start_of_an_open_value_is_exact_as_far_as_its_prefix_reaches() {
    let value = open("plugins.", "");
    let whole = Mark::End(0);

    assert_eq!(
        value.slice(Mark::Start(0), Mark::Start(3)).shape(),
        Shape::Exact("plu")
    );
    assert_eq!(
        value.slice(Mark::Start(0), Mark::Start(8)).shape(),
        Shape::Exact("plugins.")
    );
    assert_eq!(
        value.slice(Mark::Start(0), Mark::Start(9)).shape(),
        Shape::Open {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(
        value.slice(Mark::Start(2), whole).shape(),
        Shape::Open {
            prefix: "ugins.",
            suffix: ""
        }
    );
    assert_eq!(value.slice(Mark::Start(9), whole).shape(), Shape::Anything);
    assert_eq!(
        open("ab", "yz")
            .slice(Mark::Start(0), Mark::Start(3))
            .shape(),
        Shape::Open {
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
/// - from 4 before the end it is open, with no prefix and the suffix `.py`;
/// - to 1 before the end it is open, with no prefix and the suffix `.p`;
/// - from a mark counted from the end to one counted from the start it is anything.
#[test]
fn a_cut_from_the_end_of_an_open_value_is_exact_as_far_as_its_suffix_reaches() {
    let value = open("", ".py");
    let whole = Mark::End(0);

    assert_eq!(value.slice(Mark::End(2), whole).shape(), Shape::Exact("py"));
    assert_eq!(
        value.slice(Mark::End(3), whole).shape(),
        Shape::Exact(".py")
    );
    assert_eq!(
        value.slice(Mark::End(4), whole).shape(),
        Shape::Open {
            prefix: "",
            suffix: ".py"
        }
    );
    assert_eq!(
        value.slice(Mark::Start(0), Mark::End(1)).shape(),
        Shape::Open {
            prefix: "",
            suffix: ".p"
        }
    );
    assert_eq!(
        value.slice(Mark::End(2), Mark::Start(5)).shape(),
        Shape::Anything
    );
}

/// A cut of an open value's start keeps of its suffix only what every string is sure to keep.
///
/// Scenario: the open value with the prefix `ab` and the suffix `b`, which admits `ab` itself, is cut from 1 and from 2 characters after the start to the end.
///
/// Expected behavior:
/// - from 1 character it is the prefix `b` with the suffix `b`, which admits `b`, what `ab` gives;
/// - from 2 characters it is anything, which admits the empty text, what `ab` gives.
#[test]
fn a_cut_of_an_open_value_s_start_keeps_of_its_suffix_only_what_every_string_keeps() {
    let value = open("ab", "b");

    let one = value.slice(Mark::Start(1), Mark::End(0));
    let two = value.slice(Mark::Start(2), Mark::End(0));

    assert_eq!(
        one.shape(),
        Shape::Open {
            prefix: "b",
            suffix: "b"
        }
    );
    assert!(one.admits("b"));
    assert_eq!(two.shape(), Shape::Anything);
    assert!(two.admits(""));
}
