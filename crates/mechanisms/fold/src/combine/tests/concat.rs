// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of concatenation.

use super::made::{joined, set, width};
use crate::value::{Shape, Value, Width};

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
        pairs(width(4, 40)).shape(),
        Shape::Several(&set(&["p.a.x", "p.a.y", "p.b.x", "p.b.y"]))
    );
    assert_eq!(
        pairs(width(3, 40)).shape(),
        Shape::Open {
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
        pairs(width(3, 40)).shape(),
        Shape::Several(&set(&["abbc", "abc", "ac"]))
    );
    assert_eq!(
        pairs(width(2, 40)).shape(),
        Shape::Open {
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

    assert_eq!(pair(width(1, 6)).shape(), Shape::Exact("abcdef"));
    assert_eq!(
        pair(width(1, 5)).shape(),
        Shape::Open {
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
/// - any string and then `.py` is open, with no prefix and the suffix `.py`;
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
        start.shape(),
        Shape::Open {
            prefix: "plugins.",
            suffix: ""
        }
    );
    assert_eq!(
        end.shape(),
        Shape::Open {
            prefix: "",
            suffix: ".py"
        }
    );
    assert_eq!(
        both.shape(),
        Shape::Open {
            prefix: "a",
            suffix: "z"
        }
    );
    assert_eq!(
        both.concat(&end, width).shape(),
        Shape::Open {
            prefix: "a",
            suffix: ".py"
        }
    );
    assert_eq!(
        Value::literal("p.", width).concat(&both, width).shape(),
        Shape::Open {
            prefix: "p.a",
            suffix: "z"
        }
    );
    assert_eq!(
        both.concat(&Value::literal(".py", width), width).shape(),
        Shape::Open {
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
/// - any string and then the two strings are anything, since `.py` and `.pyi` share no end.
#[test]
fn several_strings_and_an_unknown_operand_are_one_prefix_the_start_that_they_share() {
    let width = Width::DEFAULT;
    let any = Value::anything();

    let started = joined(&["lib.a.", "lib.b."], width).concat(&any, width);
    let ended = any.concat(&joined(&[".py", ".pyi"], width), width);

    assert_eq!(
        started.shape(),
        Shape::Open {
            prefix: "lib.",
            suffix: ""
        }
    );
    assert_eq!(ended.shape(), Shape::Anything);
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

/// A pair is measured in characters, never in bytes.
///
/// Scenario: `é𝄞`, of 2 characters in 6 bytes, is followed by `中`, of 1 character in 3 bytes, at a length of 3 characters and at a length of 2.
///
/// Expected behavior:
/// - at a length of 3 the value is exactly `é𝄞中`, of 3 characters in 9 bytes;
/// - at a length of 2 it is the prefix `é𝄞` with the suffix `𝄞中`.
#[test]
fn a_pair_is_measured_in_characters_and_never_in_bytes() {
    let pair =
        |width: Width| Value::literal("é𝄞", width).concat(&Value::literal("中", width), width);

    assert_eq!(pair(width(1, 3)).shape(), Shape::Exact("é𝄞中"));
    assert_eq!(
        pair(width(1, 2)).shape(),
        Shape::Open {
            prefix: "é𝄞",
            suffix: "𝄞中"
        }
    );
}
