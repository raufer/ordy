// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value's tests: how it is made within a width, what it reads as, what it admits, and its order.

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use super::{Shape, Value, Width};

/// Returns the width of `strings` known strings, one or more, of `length` characters each.
const fn width(strings: usize, length: usize) -> Width {
    Width::new(
        NonZeroUsize::new(strings).expect("a width holds a string"),
        length,
    )
}

/// Returns the value of `texts` joined at a width that holds them all.
fn known(texts: &[&str]) -> Value {
    let width = width(texts.len().max(1), 40);
    texts.iter().fold(Value::nothing(), |made, text| {
        made.join(&Value::literal(text, width), width)
    })
}

/// Returns the open value of every string that starts with `prefix` and ends with `suffix`.
fn open(prefix: &str, suffix: &str) -> Value {
    let width = width(1, 40);
    Value::literal(prefix, width)
        .concat(&Value::anything(), width)
        .concat(&Value::literal(suffix, width), width)
}

/// A literal of as many characters as the width's length is one known string, and one character more leaves its two ends.
///
/// Scenario: the text `abcde`, of 5 characters, is made a literal at a width of 1 string of 5 characters, and at a width of 1 string of 4.
///
/// Expected behavior:
/// - at a length of 5 the value is exactly the one string `abcde`;
/// - at a length of 4 it is the prefix `abcd` with the suffix `bcde`.
#[test]
fn a_literal_as_long_as_the_length_is_exact_and_one_character_longer_keeps_its_two_ends() {
    let fits = Value::literal("abcde", width(1, 5));
    let passes = Value::literal("abcde", width(1, 4));

    assert_eq!(fits.shape(), Shape::Exact("abcde"));
    assert_eq!(
        passes.shape(),
        Shape::Open {
            prefix: "abcd",
            suffix: "bcde"
        }
    );
}

/// The least width, 1 string of no character, holds the empty text alone.
///
/// Scenario: the empty text and the text `ab` are each made a literal at a width of 1 string of 0 characters, the least that the type admits.
///
/// Expected behavior:
/// - the empty text is exactly the empty text;
/// - `ab` is anything, since no character of either end is kept;
/// - that value still admits `ab`.
#[test]
fn the_least_width_holds_the_empty_text_alone() {
    let least = width(1, 0);

    assert_eq!(Value::literal("", least).shape(), Shape::Exact(""));
    assert_eq!(Value::literal("ab", least).shape(), Shape::Anything);
    assert!(Value::literal("ab", least).admits("ab"));
}

/// A length counts characters, never bytes.
///
/// Scenario: the text `héllo`, of 5 characters in 6 bytes, is made a literal at a length of 5 and at a length of 4.
///
/// Expected behavior:
/// - at a length of 5 the value is exactly `héllo`;
/// - at a length of 4 it is the prefix `héll` with the suffix `éllo`.
#[test]
fn a_length_counts_characters_and_never_bytes() {
    let fits = Value::literal("héllo", width(1, 5));
    let passes = Value::literal("héllo", width(1, 4));

    assert_eq!(fits.shape(), Shape::Exact("héllo"));
    assert_eq!(
        passes.shape(),
        Shape::Open {
            prefix: "héll",
            suffix: "éllo"
        }
    );
}

/// Each of the five shapes is read from a value that holds it.
///
/// Scenario: the shape is asked of the value of no string, of one string, of two strings, of open values that hold both ends, a prefix alone and a suffix alone, and of the value of any string.
///
/// Expected behavior:
/// - no string reads as nothing;
/// - one string reads as exact, with the string;
/// - two strings read as several, in order, `a` before `b`;
/// - a prefix with a suffix reads as open, with both;
/// - a prefix alone reads as open, with the empty text for its suffix, and a suffix alone as open, with the empty text for its prefix;
/// - the value of any string reads as anything, which holds nothing.
#[test]
fn each_shape_is_read_from_a_value_that_holds_it() {
    let two = known(&["b", "a"]);
    let ordered = BTreeSet::from(["a".to_owned(), "b".to_owned()]);

    assert_eq!(Value::nothing().shape(), Shape::Nothing);
    assert_eq!(known(&["a"]).shape(), Shape::Exact("a"));
    assert_eq!(two.shape(), Shape::Several(&ordered));
    assert_eq!(
        open("a.", ".py").shape(),
        Shape::Open {
            prefix: "a.",
            suffix: ".py"
        }
    );
    assert_eq!(
        open("a.", "").shape(),
        Shape::Open {
            prefix: "a.",
            suffix: ""
        }
    );
    assert_eq!(
        open("", ".py").shape(),
        Shape::Open {
            prefix: "",
            suffix: ".py"
        }
    );
    assert_eq!(Value::anything().shape(), Shape::Anything);
}

/// The known strings are listed in order, and an open value lists none.
///
/// Scenario: the strings are asked of the value of `b`, `c` and `a` joined in that order, of the value of no string, and of an open value.
///
/// Expected behavior:
/// - the three strings come as `a`, `b`, `c`;
/// - the value of no string lists none;
/// - the open value lists none.
#[test]
fn the_known_strings_are_listed_in_order_and_an_open_value_lists_none() {
    let three = known(&["b", "c", "a"]);

    assert_eq!(three.strings().collect::<Vec<_>>(), ["a", "b", "c"]);
    assert_eq!(Value::nothing().strings().count(), 0);
    assert_eq!(open("a", "").strings().count(), 0);
}

/// A value admits its known strings alone, and an open value every string with its two ends, which may share characters.
///
/// Scenario: strings are asked of the known strings `a` and `ab`, of the open value with the prefix `ab` and the suffix `ba`, and of the value of no string.
///
/// Expected behavior:
/// - the known strings admit `a` and `ab`, and neither `b` nor the empty text;
/// - the open value admits `abba` and `ab.ba`;
/// - the open value admits `aba`, whose one `b` is in both ends;
/// - the open value admits neither `ab`, `ba` nor `abab`;
/// - the value of no string admits not even the empty text.
#[test]
fn a_value_admits_its_known_strings_alone_and_an_open_value_each_string_with_its_two_ends() {
    let strings = known(&["a", "ab"]);
    let ends = open("ab", "ba");

    assert!(strings.admits("a") && strings.admits("ab"));
    assert!(!strings.admits("b") && !strings.admits(""));
    assert!(ends.admits("abba") && ends.admits("ab.ba"));
    assert!(ends.admits("aba"));
    assert!(!ends.admits("ab") && !ends.admits("ba") && !ends.admits("abab"));
    assert!(!Value::nothing().admits(""));
}

/// The order of approximation holds between known strings and open values as their strings say.
///
/// Scenario: `at_most` is asked of known strings against known strings, of known strings against an open value, of an open value against known strings, and of open values against each other.
///
/// Expected behavior:
/// - `a` is at most `a`, `b`, and `a`, `b` is not at most `a`;
/// - the value of no string is at most every value asked, and none but itself is at most it;
/// - `a.b`, `a.c` is at most the prefix `a.`, and `a.b`, `b.c` is not;
/// - the prefix `a.` is not at most the known string `a.`;
/// - the prefix `a.b` is at most the prefix `a.`, and the prefix `a.` is not at most the prefix `a.b`;
/// - the suffix `x.py` is at most the suffix `.py`, and the suffix `.py` is not at most the suffix `x.py`;
/// - every value asked is at most the value of any string.
#[test]
fn the_order_holds_between_known_strings_and_open_values_as_their_strings_say() {
    let nothing = Value::nothing();
    let anything = Value::anything();

    assert!(known(&["a"]).at_most(&known(&["a", "b"])));
    assert!(!known(&["a", "b"]).at_most(&known(&["a"])));
    assert!(
        nothing.at_most(&nothing)
            && nothing.at_most(&known(&["a"]))
            && nothing.at_most(&open("a", ""))
    );
    assert!(!known(&["a"]).at_most(&nothing) && !anything.at_most(&nothing));
    assert!(known(&["a.b", "a.c"]).at_most(&open("a.", "")));
    assert!(!known(&["a.b", "b.c"]).at_most(&open("a.", "")));
    assert!(!open("a.", "").at_most(&known(&["a."])));
    assert!(open("a.b", "").at_most(&open("a.", "")));
    assert!(!open("a.", "").at_most(&open("a.b", "")));
    assert!(open("", "x.py").at_most(&open("", ".py")));
    assert!(!open("", ".py").at_most(&open("", "x.py")));
    for value in [nothing, known(&["a"]), open("a.", ".py"), anything.clone()] {
        assert!(value.at_most(&anything), "{value:?}");
    }
}

/// The default width is 100 strings of 1,000 characters.
///
/// Scenario: the default width is read, as the constant and as the type's default.
///
/// Expected behavior:
/// - the constant holds 100 strings and 1,000 characters;
/// - the type's default is the constant.
#[test]
fn the_default_width_is_100_strings_of_1000_characters() {
    assert_eq!(
        (Width::DEFAULT.strings(), Width::DEFAULT.length()),
        (100, 1_000)
    );
    assert_eq!(Width::default(), Width::DEFAULT);
}

/// Returns every text of up to `length` characters of `a` and `b`, the shorter first.
fn texts(length: usize) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut last = all.clone();
    for _ in 0..length {
        last = last
            .iter()
            .flat_map(|text| ['a', 'b'].map(|next| format!("{text}{next}")))
            .collect();
        all.extend(last.iter().cloned());
    }
    all
}

/// Two values are equal exactly when they admit the same strings.
///
/// Scenario: the values are every set of the 7 texts of up to 2 characters of `a` and `b`, 128 of them, and every open value whose prefix and whose suffix are each one of those 7 texts, 49 of them, the one of two empty ends being the value of any string; each two of the 177 are compared, and asked each of the 63 texts of up to 5 characters.
///
/// Expected behavior:
/// - the list holds 177 values;
/// - each value is equal to itself, and to no other value of the list;
/// - for each two different values, one of the 63 texts is admitted by one of them and not by the other.
#[test]
fn two_values_are_equal_exactly_when_they_admit_the_same_strings() {
    let short = texts(2);
    let asked = texts(5);
    let sets = (0..128_usize).map(|chosen| {
        let held: Vec<&str> = short
            .iter()
            .enumerate()
            .filter(|(index, _)| (chosen >> index) & 1 == 1)
            .map(|(_, text)| text.as_str())
            .collect();
        known(&held)
    });
    let opens = short
        .iter()
        .flat_map(|prefix| short.iter().map(move |suffix| open(prefix, suffix)));
    let values: Vec<Value> = sets.chain(opens).collect();
    assert_eq!(values.len(), 177);

    for (one_at, one) in values.iter().enumerate() {
        for (other_at, other) in values.iter().enumerate() {
            assert_eq!(one == other, one_at == other_at, "{one:?} and {other:?}");
            let apart = asked
                .iter()
                .any(|text| one.admits(text) != other.admits(text));
            assert_eq!(apart, one_at != other_at, "{one:?} and {other:?}");
        }
    }
}
