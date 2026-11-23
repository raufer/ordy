// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of how values combine: the join, concatenation, a template filled and a sequence joined.

use std::collections::BTreeSet;

use super::Part;
use crate::value::{Kind, Value, Width};

/// Returns the value of `texts` joined within `width`.
fn joined(texts: &[&str], width: Width) -> Value {
    texts.iter().fold(Value::nothing(), |made, text| {
        made.join(&Value::literal(text, width), width)
    })
}

/// Returns the set that holds `texts`.
fn set(texts: &[&str]) -> BTreeSet<String> {
    texts.iter().map(|&text| text.to_owned()).collect()
}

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
    let two = Width::new(2, 40);
    let csv = Value::literal("plugins.csv", two);
    let json = Value::literal("plugins.json", two);

    let both = csv.join(&json, two);
    let more = both.join(&Value::literal("plugins.toml", two), two);
    let ends = joined(&["a.x.py", "a.y.py"], Width::new(1, 40));

    assert_eq!(
        both.kind(),
        Kind::Several(&set(&["plugins.csv", "plugins.json"]))
    );
    assert_eq!(json.join(&csv, two), both);
    assert_eq!(
        more.kind(),
        Kind::Prefix {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(
        ends.kind(),
        Kind::Prefix {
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
    let join = joined(&["aba", "ababa"], Width::new(1, 40));

    assert_eq!(
        join.kind(),
        Kind::Prefix {
            prefix: "aba",
            suffix: "aba"
        }
    );
    assert!(join.admits("aba") && join.admits("ababa"));
}

/// A join of strings that share no start is anything, and the value of no string changes no join.
///
/// Scenario: at a width of 1 string, `csv` is joined with `json`, the value of no string with `csv`, and `csv` with the value of any string.
///
/// Expected behavior:
/// - `csv` joined with `json` is anything, with no suffix;
/// - the value of no string joined with `csv`, on either side, is exactly `csv`;
/// - `csv` joined with the value of any string is the value of any string.
#[test]
fn a_join_of_strings_that_share_no_end_is_anything_and_nothing_changes_no_join() {
    let one = Width::new(1, 40);
    let csv = Value::literal("csv", one);

    assert_eq!(
        csv.join(&Value::literal("json", one), one).kind(),
        Kind::Anything { suffix: "" }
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
    let width = Width::new(4, 40);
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
        open.join(&known, width).kind(),
        Kind::Prefix {
            prefix: "a.",
            suffix: ".py"
        }
    );
    assert_eq!(known.join(&open, width), open.join(&known, width));
    assert_eq!(
        open.join(&other, width).kind(),
        Kind::Prefix {
            prefix: "a.",
            suffix: ".py"
        }
    );
}

/// A concatenation of known strings is every pair at the width, and what the pairs share one pair past it.
///
/// Scenario: `p.a` and `p.b` are followed by `.x` and `.y`, which makes 4 pairs, at a width of 4 strings and at a width of 3.
///
/// Expected behavior:
/// - at 4 strings the value is the four pairs, in order;
/// - at 3 strings it is the prefix `p.` with no suffix.
#[test]
fn a_concatenation_is_every_pair_at_the_width_and_what_the_pairs_share_one_pair_past_it() {
    let pairs =
        |width: Width| joined(&["p.a", "p.b"], width).concat(&joined(&[".x", ".y"], width), width);

    assert_eq!(
        pairs(Width::new(4, 40)).kind(),
        Kind::Several(&set(&["p.a.x", "p.a.y", "p.b.x", "p.b.y"]))
    );
    assert_eq!(
        pairs(Width::new(3, 40)).kind(),
        Kind::Prefix {
            prefix: "p.",
            suffix: ""
        }
    );
}

/// Two pairs that make one string count once towards the width.
///
/// Scenario: `a` and `ab` are followed by `bc` and `c`, whose 4 pairs make the 3 strings `abc`, `ac` and `abbc`: the last pair made, `ab` and `c`, is `abc` again, when 3 strings are held already. The pairs are made at a width of 3 strings and at a width of 2.
///
/// Expected behavior:
/// - at 3 strings the value is the three strings;
/// - at 2 strings it is the prefix `a` with the suffix `c`.
#[test]
fn two_pairs_that_make_one_string_count_once_towards_the_width() {
    let pairs =
        |width: Width| joined(&["a", "ab"], width).concat(&joined(&["bc", "c"], width), width);

    assert_eq!(
        pairs(Width::new(3, 40)).kind(),
        Kind::Several(&set(&["abbc", "abc", "ac"]))
    );
    assert_eq!(
        pairs(Width::new(2, 40)).kind(),
        Kind::Prefix {
            prefix: "a",
            suffix: "c"
        }
    );
}

/// A pair of one character more than the length leaves the two ends of the pairs.
///
/// Scenario: `abc` is followed by `def` at a length of 6 characters and at a length of 5.
///
/// Expected behavior:
/// - at a length of 6 the value is exactly `abcdef`;
/// - at a length of 5 it is the prefix `abcde` with the suffix `bcdef`.
#[test]
fn a_pair_of_one_character_more_than_the_length_leaves_the_two_ends() {
    let pair =
        |width: Width| Value::literal("abc", width).concat(&Value::literal("def", width), width);

    assert_eq!(pair(Width::new(1, 6)).kind(), Kind::Exact("abcdef"));
    assert_eq!(
        pair(Width::new(1, 5)).kind(),
        Kind::Prefix {
            prefix: "abcde",
            suffix: "bcdef"
        }
    );
}

/// A concatenation with an operand that is not known keeps the start before it and the end after it.
///
/// Scenario: at the default width, `plugins.` is followed by any string; any string by `.py`; and `a` by any string and then by `z`.
///
/// Expected behavior:
/// - `plugins.` and then any string is the prefix `plugins.`, with no suffix;
/// - any string and then `.py` is anything, with the suffix `.py`;
/// - `a`, any string and `z` is the prefix `a` with the suffix `z`;
/// - two open values in a row keep the prefix of the first and the suffix of the second, `a` and `.py`;
/// - `p.` before that open value of `a` and `z` gives the prefix `p.a` with the suffix `z`, and `.py` after it the prefix `a` with the suffix `z.py`.
#[test]
fn a_concatenation_with_an_unknown_operand_keeps_the_start_before_it_and_the_end_after_it() {
    let width = Width::DEFAULT;
    let any = Value::anything();
    let start = Value::literal("plugins.", width).concat(&any, width);
    let end = any.concat(&Value::literal(".py", width), width);
    let both = Value::literal("a", width)
        .concat(&any, width)
        .concat(&Value::literal("z", width), width);

    assert_eq!(
        start.kind(),
        Kind::Prefix {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(end.kind(), Kind::Anything { suffix: ".py" });
    assert_eq!(
        both.kind(),
        Kind::Prefix {
            prefix: "a",
            suffix: "z"
        }
    );
    assert_eq!(
        both.concat(&end, width).kind(),
        Kind::Prefix {
            prefix: "a",
            suffix: ".py"
        }
    );
    assert_eq!(
        Value::literal("p.", width).concat(&both, width).kind(),
        Kind::Prefix {
            prefix: "p.a",
            suffix: "z"
        }
    );
    assert_eq!(
        both.concat(&Value::literal(".py", width), width).kind(),
        Kind::Prefix {
            prefix: "a",
            suffix: "z.py"
        }
    );
}

/// Several known strings followed by an unknown operand are one prefix, the start that they share.
///
/// Scenario: at the default width, the two strings `lib.a.` and `lib.b.` are followed by any string, and any string is followed by the two strings `.py` and `.pyi`.
///
/// Expected behavior:
/// - the two strings and then any string are the prefix `lib.`, with no suffix;
/// - any string and then the two strings are anything, with no suffix, since `.py` and `.pyi` share no end.
#[test]
fn several_strings_and_an_unknown_operand_are_one_prefix_the_start_that_they_share() {
    let width = Width::DEFAULT;
    let any = Value::anything();

    let started = joined(&["lib.a.", "lib.b."], width).concat(&any, width);
    let ended = any.concat(&joined(&[".py", ".pyi"], width), width);

    assert_eq!(
        started.kind(),
        Kind::Prefix {
            prefix: "lib.",
            suffix: ""
        }
    );
    assert_eq!(ended.kind(), Kind::Anything { suffix: "" });
}

/// A concatenation with the value of no string is the value of no string.
///
/// Scenario: at the default width, the value of no string stands on each side of a known string and of the value of any string.
///
/// Expected behavior:
/// - before and after the known string, the result is the value of no string;
/// - before and after the value of any string, the result is the value of no string.
#[test]
fn a_concatenation_with_the_value_of_no_string_is_the_value_of_no_string() {
    let width = Width::DEFAULT;
    let nothing = Value::nothing();
    let known = Value::literal("a", width);
    let any = Value::anything();

    assert_eq!(nothing.concat(&known, width), nothing);
    assert_eq!(known.concat(&nothing, width), nothing);
    assert_eq!(nothing.concat(&any, width), nothing);
    assert_eq!(any.concat(&nothing, width), nothing);
}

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
    let package = Value::literal("plugins", width);
    let names = joined(&["csv", "json"], width);
    let any = Value::anything();

    let known = Value::fill(
        &[Part::Hole(&package), Part::Text("."), Part::Hole(&names)],
        width,
    );
    let open = Value::fill(
        &[Part::Hole(&package), Part::Text("."), Part::Hole(&any)],
        width,
    );

    assert_eq!(
        known.kind(),
        Kind::Several(&set(&["plugins.csv", "plugins.json"]))
    );
    assert_eq!(
        open.kind(),
        Kind::Prefix {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(Value::fill(&[], width).kind(), Kind::Exact(""));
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

    assert_eq!(Value::joined(&dot, &[], width).kind(), Kind::Exact(""));
    assert_eq!(
        Value::joined(&dot, std::slice::from_ref(&a), width).kind(),
        Kind::Exact("a")
    );
    assert_eq!(
        Value::joined(&dot, &[a.clone(), middle, d.clone()], width).kind(),
        Kind::Several(&set(&["a.b.d", "a.c.d"]))
    );
    assert_eq!(
        Value::joined(&Value::anything(), &[a, d], width).kind(),
        Kind::Prefix {
            prefix: "a",
            suffix: "d"
        }
    );
}
