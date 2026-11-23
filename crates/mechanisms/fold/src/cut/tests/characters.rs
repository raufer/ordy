// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what a cut counts: characters, never bytes, and the least length of an open value's strings.

use super::made::{exact, open};
use crate::cut::{Absent, At, Keep, Mark};
use crate::value::Shape;

/// A cut of a known string counts characters, never bytes, and a combining mark is a character of its own.
///
/// Scenario: the text is `a`, `é`, `中`, `𝄞`, `e`, the combining acute accent and `b`: 7 characters in 1, 2, 3, 4, 1, 2 and 1 bytes. It is cut between marks counted from each end, at the first `中`, and at the last combining accent.
///
/// Expected behavior:
/// - from 1 after the start to 1 before the end is the 5 characters between `a` and `b`;
/// - from 5 after the start to the end is the accent and `b`, the accent cut from its `e`;
/// - from 3 before the end to the end is `e`, the accent and `b`;
/// - before the first `中` is `aé`, and after it `𝄞`, `e`, the accent and `b`;
/// - before the last accent is `aé中𝄞e`, and after it `b`.
#[test]
fn a_cut_of_a_known_string_counts_characters_and_never_bytes() {
    let value = exact("aé中𝄞e\u{301}b");
    let end = Mark::End(0);

    assert_eq!(
        value.slice(Mark::Start(1), Mark::End(1)).shape(),
        Shape::Exact("é中𝄞e\u{301}")
    );
    assert_eq!(
        value.slice(Mark::Start(5), end).shape(),
        Shape::Exact("\u{301}b")
    );
    assert_eq!(
        value.slice(Mark::End(3), end).shape(),
        Shape::Exact("e\u{301}b")
    );
    assert_eq!(
        value
            .cut("中", At::First, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Exact("aé")
    );
    assert_eq!(
        value
            .cut("中", At::First, Keep::After, Absent::Whole)
            .shape(),
        Shape::Exact("𝄞e\u{301}b")
    );
    assert_eq!(
        value
            .cut("\u{301}", At::Last, Keep::Before, Absent::Whole)
            .shape(),
        Shape::Exact("aé中𝄞e")
    );
    assert_eq!(
        value
            .cut("\u{301}", At::Last, Keep::After, Absent::Whole)
            .shape(),
        Shape::Exact("b")
    );
}

/// A cut of an open value counts characters, never bytes.
///
/// Scenario: open values whose ends hold characters of 2, 3 and 4 bytes are cut. The prefix `é.b` with the suffix `b` is cut after its first `.`, which ends 2 characters, 3 bytes, into it. The prefix `abé` is cut before the first `éé`, a separator of 2 characters in 4 bytes, which may start at the prefix's last character. The prefix `é中𝄞` is cut from 1 character after the start, and to 2 characters after it. The suffix `é中𝄞` is cut from 2 characters before the end, and to 1 character before it.
///
/// Expected behavior:
/// - after the `.` is the prefix `b` with the suffix `b`: a cut of 2 characters leaves 1 of the suffix;
/// - before `éé` is the prefix `ab`, all but the 1 character that an occurrence may start in;
/// - from 1 character after the start is the prefix `中𝄞`, and to 2 characters after it exactly `é中`;
/// - from 2 characters before the end is exactly `中𝄞`, and to 1 character before it the suffix `é中` with no prefix.
#[test]
fn a_cut_of_an_open_value_counts_characters_and_never_bytes() {
    let started = open("é中𝄞", "");
    let ended = open("", "é中𝄞");
    let after = open("é.b", "b").cut(".", At::First, Keep::After, Absent::Whole);
    let before = open("abé", "").cut("éé", At::First, Keep::Before, Absent::Whole);

    assert_eq!(
        after.shape(),
        Shape::Open {
            prefix: "b",
            suffix: "b"
        }
    );
    assert_eq!(
        before.shape(),
        Shape::Open {
            prefix: "ab",
            suffix: ""
        }
    );
    assert_eq!(
        started.slice(Mark::Start(1), Mark::End(0)).shape(),
        Shape::Open {
            prefix: "中𝄞",
            suffix: ""
        }
    );
    assert_eq!(
        started.slice(Mark::Start(0), Mark::Start(2)).shape(),
        Shape::Exact("é中")
    );
    assert_eq!(
        ended.slice(Mark::End(2), Mark::End(0)).shape(),
        Shape::Exact("中𝄞")
    );
    assert_eq!(
        ended.slice(Mark::Start(0), Mark::End(1)).shape(),
        Shape::Open {
            prefix: "",
            suffix: "é中"
        }
    );
}

/// A cut of the start leaves of a suffix that is longer than the prefix what the longer end is sure to leave.
///
/// Scenario: every string of an open value holds at least the characters of its longer end. The prefix `a.` with the suffix `xyz`, whose strings hold 3 characters or more, is cut after its first `.`, a cut of 2 characters; and the prefix `a` with the suffix `xyz` is cut from 2 characters after the start.
///
/// Expected behavior:
/// - after the `.` is the suffix `z` with no prefix: 3 less 2 characters of the suffix are left;
/// - from 2 characters after the start is the suffix `z` with no prefix.
#[test]
fn a_cut_of_the_start_leaves_of_a_longer_suffix_what_the_longer_end_leaves() {
    let after = open("a.", "xyz").cut(".", At::First, Keep::After, Absent::Whole);
    let from = open("a", "xyz").slice(Mark::Start(2), Mark::End(0));

    assert_eq!(
        after.shape(),
        Shape::Open {
            prefix: "",
            suffix: "z"
        }
    );
    assert_eq!(
        from.shape(),
        Shape::Open {
            prefix: "",
            suffix: "z"
        }
    );
}
