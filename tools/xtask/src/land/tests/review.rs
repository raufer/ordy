// SPDX-License-Identifier: MIT OR Apache-2.0
//! The record line, read in the form that `REVIEW.md` gives.

use crate::land::description::section;
use crate::land::review::{FORM, Kind, Record, opens_as_record, record};

/// The review standard, the one home of a record line's form.
const REVIEW: &str = include_str!("../../../../../REVIEW.md");

/// A line of the form, whole.
const LINE: &str = "first · high · cap 7 · 412 lines · head 1a2b3c4d5e · 3.2 min · 4 findings: fixed 3, declined 1, deferred 0";

/// The form of a record line is `REVIEW.md`'s, and its two examples read as
/// they say.
///
/// Scenario: the section "The record a review leaves" is read from
/// `REVIEW.md` itself: its line of the form, which opens `- <first|`, and
/// its example lines, which open `- first · ` or `- follow-up · `.
///
/// Expected behavior:
/// - the form's line is the one that a fix of `land` writes out;
/// - the section holds two examples;
/// - the form, its ten places filled in order with the first example's
///   values, is the first example;
/// - the first example reads as a first review at the depth `high`, cap 7,
///   412 lines, head `1a2b3c4d5e`, 3.2 minutes, 4 findings of which 3 fixed,
///   1 declined and none deferred;
/// - the second reads as a follow-up at the depth `medium`, cap 5, 38
///   lines, head `6f7a8b9c0d`, 1.4 minutes, 1 finding, fixed.
#[test]
fn the_form_of_a_record_line_is_review_md_s_and_its_two_examples_read_as_they_say() {
    let leaves = section(REVIEW, "The record a review leaves").expect("the section is there");
    let form = leaves
        .lines()
        .find(|line| line.starts_with("- <first|"))
        .expect("the form's line is there");
    let examples: Vec<&str> = leaves
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter(|line| line.starts_with("first · ") || line.starts_with("follow-up · "))
        .collect();
    let values = [
        "first",
        "high",
        "7",
        "412",
        "1a2b3c4d5e",
        "3.2",
        "4",
        "3",
        "1",
        "0",
    ];
    let mut filled = form.to_owned();
    for value in values {
        let start = filled.find('<').expect("a place to fill");
        let end = filled.find('>').expect("the place closes");
        filled.replace_range(start..=end, value);
    }

    assert_eq!(form, FORM);
    assert_eq!(examples.len(), 2);
    assert_eq!(filled, format!("- {}", examples[0]));
    assert_eq!(
        record(examples[0]),
        Some(Record {
            kind: Kind::First,
            depth: "high".to_owned(),
            cap: 7,
            lines: 412,
            head: "1a2b3c4d5e".to_owned(),
            minutes: "3.2".to_owned(),
            findings: 4,
            fixed: 3,
            declined: 1,
            deferred: 0,
        })
    );
    assert_eq!(
        record(examples[1]),
        Some(Record {
            kind: Kind::FollowUp,
            depth: "medium".to_owned(),
            cap: 5,
            lines: 38,
            head: "6f7a8b9c0d".to_owned(),
            minutes: "1.4".to_owned(),
            findings: 1,
            fixed: 1,
            declined: 0,
            deferred: 0,
        })
    );
}

/// A line out of the form in any one of its parts is no record, and a line
/// at each end of a part's range is one.
///
/// Scenario: a line of the form is changed in one place at a time: its
/// kind, its depth, the words `cap`, `lines`, `head`, `min`, the head's
/// length and characters at both ends of their ranges, the minutes' point,
/// the noun after one finding and after more, the counts, a part more, a
/// sign, and a full stop at its end; beside each, lines that differ only
/// where the form allows.
///
/// Expected behavior:
/// - each changed line reads as no record;
/// - the line itself, a second, a follow-up, the depth `xhigh`, whole
///   minutes, a head of digits alone and one of the letters `a` to `f`,
///   `1 finding` and `0 findings` each read as a record.
#[test]
fn a_line_out_of_the_form_in_any_one_part_is_no_record_and_one_at_a_range_s_end_is_one() {
    let changed = |from: &str, to: &str| {
        assert_eq!(LINE.matches(from).count(), 1, "{from}");
        LINE.replacen(from, to, 1)
    };
    let refused = [
        changed("first", "third"),
        changed("high", "High"),
        changed(" high ", "  "),
        changed("cap 7", "cap seven"),
        changed("cap 7", "7"),
        changed("412 lines", "412 line"),
        changed("head 1a2b3c4d5e", "1a2b3c4d5e"),
        changed("1a2b3c4d5e", "1a2b3c4d5"),
        changed("1a2b3c4d5e", "1a2b3c4d5ef"),
        changed("1a2b3c4d5e", "1A2B3C4D5E"),
        changed("1a2b3c4d5e", "1a2b3c4d5g"),
        changed("1a2b3c4d5e", "1a2b3c4d5/"),
        changed("1a2b3c4d5e", "1a2b3c4d5:"),
        changed("1a2b3c4d5e", "1a2b3c4d5`"),
        changed("3.2 min", "3.2 minutes"),
        changed("3.2 min", "3. min"),
        changed("3.2 min", ".2 min"),
        changed("3.2 min", "3.2.1 min"),
        changed("4 findings", "4 finding"),
        changed("4 findings:", "4 findings"),
        changed("4 findings", "+4 findings"),
        changed(", deferred 0", ""),
        changed("fixed 3", "mended 3"),
        format!("{LINE} · extra"),
        format!("{LINE}."),
        "first · high · cap 7 · 412 lines · head 1a2b3c4d5e · 3.2 min · 1 findings: fixed 1, declined 0, deferred 0".to_owned(),
    ];
    let accepted = [
        LINE.to_owned(),
        changed("first", "second"),
        changed("first", "follow-up"),
        changed("high", "xhigh"),
        changed("3.2 min", "33 min"),
        changed("1a2b3c4d5e", "0123456789"),
        changed("1a2b3c4d5e", "abcdefabcd"),
        "first · high · cap 7 · 412 lines · head 1a2b3c4d5e · 3.2 min · 1 finding: fixed 1, declined 0, deferred 0".to_owned(),
        "first · high · cap 7 · 412 lines · head 1a2b3c4d5e · 3.2 min · 0 findings: fixed 0, declined 0, deferred 0".to_owned(),
    ];

    for line in &refused {
        assert_eq!(record(line), None, "{line}");
    }
    for line in &accepted {
        assert!(record(line).is_some(), "{line}");
    }
}

/// A line opens as a record when it opens with `first`, `second` or
/// `follow-up` and the mark that parts a record's parts.
///
/// Scenario: seven lines are asked whether they open as a record.
///
/// Expected behavior:
/// - `first · x`, `second · x` and `follow-up · x` do;
/// - `first: x`, `firstly · x`, `The first · x` and `follow-up x` do not.
#[test]
fn a_line_opens_as_a_record_with_its_kind_and_the_mark_that_parts_its_parts() {
    assert!(opens_as_record("first · x"));
    assert!(opens_as_record("second · x"));
    assert!(opens_as_record("follow-up · x"));
    for line in ["first: x", "firstly · x", "The first · x", "follow-up x"] {
        assert!(!opens_as_record(line), "{line}");
    }
}

/// A `second` line reads as the kind `second`, with the rest of its parts.
///
/// Scenario: the line of the form whose kind is `second`.
///
/// Expected behavior:
/// - the line of the form names `first` once, which is made `second`;
/// - it reads as a review of the kind `second` at the depth `high`, cap 7,
///   412 lines, head `1a2b3c4d5e`, 3.2 minutes, 4 findings of which 3
///   fixed, 1 declined and none deferred.
#[test]
fn a_second_line_reads_as_the_kind_second() {
    assert_eq!(LINE.matches("first").count(), 1);
    let second = LINE.replacen("first", "second", 1);

    assert_eq!(
        record(&second),
        Some(Record {
            kind: Kind::Second,
            depth: "high".to_owned(),
            cap: 7,
            lines: 412,
            head: "1a2b3c4d5e".to_owned(),
            minutes: "3.2".to_owned(),
            findings: 4,
            fixed: 3,
            declined: 1,
            deferred: 0,
        })
    );
}
