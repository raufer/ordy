// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each refusal of a text, with its byte and its text (8.5, 8.8, 8.11, 8.13, 8.18, 8.19, 8.22 to 8.24 and 8.29 of `docs/spec/selector.md`).

use crate::{Place, Reason, Selector};

/// Returns the byte at which `text`, read from the folder `shop`, is
/// refused, and why.
fn refused(text: &str) -> Option<(usize, Reason)> {
    let refusal = Selector::read(text, "shop").err()?;
    Some((refusal.at, refusal.reason))
}

/// Returns the text of the refusal of `text`.
fn said(text: &str) -> Option<String> {
    let refusal = Selector::read(text, "shop").err()?;
    Some(refusal.to_string())
}

/// Holds that the refusal of each text of `pairs` says what stands beside it.
fn assert_said(pairs: &[(&str, &str)]) {
    for (text, expected) in pairs {
        assert_eq!(
            said(text),
            Some(format!("The selector is refused at its byte {expected}")),
            "{text}"
        );
    }
}

/// A text with a part missing is refused at the byte where the part would stand, for the part.
///
/// Scenario: texts that lack a selector, a parenthesis, a name, an option, its value or a closing quote, at the end and before another word.
///
/// Expected behavior:
/// - each is refused at that byte, for the part that it lacks.
#[test]
fn a_text_with_a_part_missing_is_refused_where_the_part_would_stand() {
    for (text, byte, reason) in [
        ("", 0, Reason::NoSelector),
        ("//a union ", 10, Reason::NoSelector),
        ("()", 1, Reason::NoSelector),
        ("reach(,", 6, Reason::NoSelector),
        ("= //a", 0, Reason::NoSelector),
        ("except //a", 0, Reason::NoSelector),
        ("reach //a", 6, Reason::NotOpened),
        ("siblings", 8, Reason::NotOpened),
        ("(//a", 4, Reason::NotClosed),
        ("reach(//a", 9, Reason::NotClosed),
        ("siblings(self", 13, Reason::NotClosed),
        (
            "//a //b)",
            4,
            Reason::Unknown {
                place: Place::Operator,
                word: "//b".to_owned(),
                nearest: None,
            },
        ),
        ("//a)", 3, Reason::NotEnded),
        ("//a \"b\"", 4, Reason::NotEnded),
        ("\"a", 0, Reason::NotUnquoted),
        ("//a \"a", 4, Reason::NotUnquoted),
        ("unit:\"a", 5, Reason::NotUnquoted),
        ("reach(//a, \"", 11, Reason::NotUnquoted),
        ("unit:", 5, Reason::NoName),
        ("unit: \"a\"", 5, Reason::NoName),
        ("unit: \"a", 5, Reason::NoName),
        ("ext:\"\"", 4, Reason::NoName),
        ("reach(//a,)", 10, Reason::NoOption),
        ("reach(//a, when)", 15, Reason::NoValue),
        ("reach(//a, when=)", 16, Reason::NoValue),
        ("siblings(//a)", 9, Reason::NotSelf),
    ] {
        assert_eq!(refused(text), Some((byte, reason)), "{text}");
    }
}

/// Two different operators side by side are refused at the second, with both readings.
///
/// Scenario: a union and a difference of three paths, a chain of one operator with another at its end and a third after it, and an operation in parentheses before the two.
///
/// Expected behavior:
/// - each is refused at the first operator that differs, with its two readings up to the selector after it, each read without a refusal.
#[test]
fn two_different_operators_side_by_side_are_refused_with_both_readings() {
    for (text, byte, left, right) in [
        (
            "a union //b except //c",
            12,
            "(//shop/a union //b) except //c",
            "//shop/a union (//b except //c)",
        ),
        (
            "//a except //b except //c intersect self union //d",
            26,
            "(//a except //b except //c) intersect self",
            "//a except //b except (//c intersect self)",
        ),
        (
            "(//a union //b) union (//c except //d) except //e",
            39,
            "(//a union //b union (//c except //d)) except //e",
            "//a union //b union (//c except //d except //e)",
        ),
    ] {
        let mixed = Reason::Mixed {
            left: left.to_owned(),
            right: right.to_owned(),
        };

        assert_eq!(refused(text), Some((byte, mixed)), "{text}");
        assert_eq!(refused(left), None, "{left}");
        assert_eq!(refused(right), None, "{right}");
    }
}

/// A word that is not known in its place is refused with the nearest word known there, where one is near.
///
/// Scenario: in each place, a word one or two characters off a word known there, and a word near none; and a word as near to two known words.
///
/// Expected behavior:
/// - each is refused at its first byte, a kind's after its colon, with the place, the word, and the nearest or none;
/// - of two as near, the first of the place's words is named.
#[test]
fn a_word_that_is_not_known_in_its_place_is_refused_with_the_nearest() {
    for (text, byte, place, word, nearest) in [
        ("raech(//a)", 0, Place::Call, "raech", Some("reach")),
        ("REACH(//a)", 0, Place::Call, "REACH", None),
        (
            "importer(//a)",
            0,
            Place::Call,
            "importer",
            Some("importers"),
        ),
        ("siblins(self)", 0, Place::Call, "siblins", Some("siblings")),
        ("//a unoin //b", 4, Place::Operator, "unoin", Some("union")),
        ("//a minus //b", 4, Place::Operator, "minus", None),
        (
            "reach(//a, whem=x)",
            11,
            Place::Option,
            "whem",
            Some("when"),
        ),
        (
            "reach(//a, mechanisms=x)",
            11,
            Place::Option,
            "mechanisms",
            None,
        ),
        ("reach(//a, when=import)", 16, Place::Point, "import", None),
        (
            "reach(//a, when=at_import)",
            16,
            Place::Point,
            "at_import",
            Some("at-import"),
        ),
        ("kind:tests", 5, Place::Kind, "tests", Some("test")),
        ("kind:", 5, Place::Kind, "", None),
        ("units:a", 0, Place::Prefix, "units", Some("unit")),
        ("path:a", 0, Place::Prefix, "path", None),
        ("import(//a)", 0, Place::Call, "import", Some("imports")),
        ("importe(//a)", 0, Place::Call, "importe", Some("imports")),
    ] {
        let unknown = Reason::Unknown {
            place,
            word: word.to_owned(),
            nearest,
        };

        assert_eq!(refused(text), Some((byte, unknown)), "{text}");
    }
}

/// The prefixes kept for a later version, the options not taken or given again, and the paths that are none are refused, each for its own reason.
///
/// Scenario: `tag:` and `changed:` with a name; each option given to a call that does not take it; each given twice to a reach; a path that climbs above the top, one that begins with one slash, and one whose two dots follow a glob; an external package whose name ends with a dot, begins with one or holds two together; and 65 parentheses, 65 calls, 64 parentheses and a call, and 64 parentheses and `siblings(self)`.
///
/// Expected behavior:
/// - each is refused at its byte, a path and a package at their starts and what is too deep at the 65th parenthesis, for its reason.
#[test]
fn what_is_kept_not_taken_given_again_no_path_or_too_deep_is_refused() {
    let taken = |option, call| Reason::NotTaken { option, call };
    for (text, byte, reason) in [
        ("tag:router", 0, Reason::Tag),
        ("//a union changed:main", 10, Reason::Changed),
        (
            "imports(//a, avoiding=//b)",
            13,
            taken("avoiding", "imports"),
        ),
        (
            "importers(//a, avoiding=//b)",
            15,
            taken("avoiding", "importers"),
        ),
        ("units(//a, when=loaded)", 11, taken("when", "units")),
        ("files(//a, avoiding=//b)", 11, taken("avoiding", "files")),
        (
            "reach(//a, when=loaded, avoiding=//b, when=loaded)",
            38,
            Reason::Again { option: "when" },
        ),
        (
            "reach(//a, avoiding=//b, avoiding=//c)",
            25,
            Reason::Again { option: "avoiding" },
        ),
        ("../../a", 0, Reason::Climbs),
        ("self union \"//..\"", 11, Reason::Climbs),
        ("/a", 0, Reason::OneSlash),
        ("a*b/..", 0, Reason::UpFromAGlob),
        ("ext:google.", 0, Reason::NotDotted),
        ("//a union ext:.google", 10, Reason::NotDotted),
        ("ext:\"google..cloud\"", 0, Reason::NotDotted),
    ] {
        assert_eq!(refused(text), Some((byte, reason)), "{text}");
    }
    let deep = |opened: &str, count: usize, inside: &str| {
        format!("{}{inside}{}", opened.repeat(count), ")".repeat(count))
    };
    assert_eq!(refused(&deep("(", 65, "//a")), Some((64, Reason::TooDeep)));
    assert_eq!(
        refused(&deep("units(", 65, "//a")),
        Some((389, Reason::TooDeep))
    );
    assert_eq!(
        refused(&deep("(", 64, "reach(//a)")),
        Some((69, Reason::TooDeep))
    );
    assert_eq!(
        refused(&deep("(", 64, "siblings(self)")),
        Some((72, Reason::TooDeep))
    );
}

/// The text of a refusal of a word that is not known in its place names the word, and the nearest word known there or all of them.
///
/// Scenario: a text is read for a word with a nearest word, and one with none for each place.
///
/// Expected behavior:
/// - each text is as written here, with its byte.
#[test]
fn the_text_of_a_word_that_is_not_known_names_the_nearest_or_all_that_are() {
    assert_said(&[
        (
            "//a unoin //b",
            "4: `unoin` is no operator of a selector. Write `union`, the nearest.",
        ),
        (
            "//a minus //b",
            "4: `minus` is no operator of a selector. Write one of `union`, `intersect`, `except`.",
        ),
        (
            "f(//a)",
            "0: `f` is no call of a selector. Write one of `reach`, `dependents`, `imports`, `importers`, `units`, `files`, `siblings`.",
        ),
        (
            "reach(//a, x=1)",
            "11: `x` is no option of a selector. Write one of `when`, `avoiding`.",
        ),
        (
            "reach(//a, when=x)",
            "16: `x` is no point of a selector. Write one of `at-import`, `loaded`, `mentioned`.",
        ),
        (
            "kind:x",
            "5: `x` is no kind of a selector. Write one of `source`, `test`.",
        ),
        (
            "x:a",
            "0: `x` is no prefix of a selector. Write one of `unit`, `ext`, `kind`, `missing`.",
        ),
    ]);
}

/// The text of a refusal for a part that is missing says which, and what to write.
///
/// Scenario: a text is read that lacks each part.
///
/// Expected behavior:
/// - each text is as written here, with its byte.
#[test]
fn the_text_of_a_part_that_is_missing_says_which_and_what_to_write() {
    assert_said(&[
        (
            "",
            "0: a selector is missing. Write a path, a unit, a kind, an external package, a call or a selector in parentheses.",
        ),
        (
            "reach",
            "5: a `(` is missing. Write the call with its parentheses.",
        ),
        (
            "(//a",
            "4: a `)` is missing. Close each `(` that is opened.",
        ),
        (
            "//a)",
            "3: the text goes on after the selector. Write `union`, `intersect` or `except` before another selector, or leave the rest out.",
        ),
        (
            "\"a",
            "0: a double quote is not closed. Close it: no path or name holds a double quote.",
        ),
        (
            "unit:",
            "5: a name is missing. Write it against its prefix, with no space between the two.",
        ),
        (
            "reach(//a,)",
            "10: an option is missing. Write it after the `,`, or leave the `,` out.",
        ),
        (
            "reach(//a, when)",
            "15: an option has no value. Write `=` and the value after its key.",
        ),
        (
            "siblings(//a)",
            "9: `siblings` is given something other than `self`. Write `siblings(self)`.",
        ),
    ]);
}

/// The text of every other refusal says what happened and what to write.
///
/// Scenario: a text is read of two operators side by side, of an option not taken and one given again, of each prefix kept, of each path that is none, and too deep.
///
/// Expected behavior:
/// - each text is as written here, with its byte.
#[test]
fn the_text_of_every_other_refusal_says_what_happened_and_what_to_write() {
    assert_said(&[
        (
            "//a union //b except //c",
            "14: two different operators stand side by side. Write `(//a union //b) except //c` or `//a union (//b except //c)`.",
        ),
        (
            "units(//a, when=loaded)",
            "11: `units` takes no option `when`. Leave it out, or use a call that takes it.",
        ),
        (
            "reach(//a, when=loaded, when=loaded)",
            "24: the option `when` is given again. Give each option of a call once.",
        ),
        (
            "tag:a",
            "0: this version does not read `tag:`. Name the units by `unit:`, or the files by their paths.",
        ),
        (
            "changed:a",
            "0: this version does not read `changed:`. Name the files that changed by their paths.",
        ),
        (
            "//..",
            "0: a path climbs above the codebase's top. Write a path of the codebase, from its top with `//`.",
        ),
        (
            "/a",
            "0: a path begins with one `/`. Write a path from the codebase's top with `//`, or one from the selector's home with no `/`.",
        ),
        (
            "*/..",
            "0: a `..` stands after a part that holds `*`. Write the path without the part and the `..`.",
        ),
        (
            &"(".repeat(65),
            "64: parentheses and calls stand within each other 65 deep. Write the selector with 64 at most.",
        ),
    ]);
}
