// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lines inside a bracket that the parser reads as blocks where it takes
//! the bracket for unclosed: a test for each shape, each reading its shape
//! by its place in [`INSIDE`] or [`AMONG`], so that no test grows with the
//! lists, and a test that holds each list, so that a shape added owes a test
//! of its own. Each line stands one space deeper than the one before, so a
//! text grows with the square of its repetitions: past the bound each shape
//! is read at [`FAR`] repetitions, a text of about 25 megabytes, where the
//! shapes of `shapes.rs` are read at 10,000.

use super::shapes::{Shape, assert_capped_and_never_ended_at, deeper};

/// How many repetitions of a shape are read far past the bound: the first
/// thousand at which a reading with no cap ends the process, its parser's
/// stack overflowed, for each shape here whose lines nest with nothing
/// closing them between; at 6,000 such a reading answers.
const FAR: usize = 7_000;

/// The shapes of lines inside a bracket that nothing closes, by name, the
/// most repetitions of each that are read with no cap, and its text.
const INSIDE: [Shape; 7] = [
    ("a space deeper", 1_364, |n| {
        format!("x = f(\n{}", deeper("", "for x in a,:", "\n", n))
    }),
    ("a form feed before the spaces", 1_364, |n| {
        format!("x = f(\n{}", deeper("\x0c", "for x in a,:", "\n", n))
    }),
    ("a backslash before the spaces", 1_364, |n| {
        format!("x = f(\n{}", deeper("\\\n", "for x in a,:", "\n", n))
    }),
    ("lines ended by a bare carriage return", 1_364, |n| {
        format!("x = f(\r{}", deeper("", "for x in a,:", "\r", n))
    }),
    (
        "lines ended by a carriage return and a line feed",
        1_364,
        |n| format!("x = f(\r\n{}", deeper("", "for x in a,:", "\r\n", n)),
    ),
    ("a backslash and a bare carriage return", 1_364, |n| {
        format!("x = f(\n{}", deeper("\\\r", "for x in a,:", "\n", n))
    }),
    (
        "a backslash, a carriage return and a line feed",
        1_364,
        |n| format!("x = f(\n{}", deeper("\\\r\n", "for x in a,:", "\n", n)),
    ),
];

/// The shapes of lines among parentheses that close late or close nothing.
const AMONG: [Shape; 3] = [
    ("the bracket closed at the end", 2_046, |n| {
        format!("x = f(\n{})\n", deeper("", "for x in a,:", "\n", n))
    }),
    ("a parenthesis after every tenth line", 1_385, |n| {
        strayed("x = f(\n", n)
    }),
    ("a parenthesis among a square bracket's lines", 1_364, |n| {
        strayed("x = f[\n", n)
    }),
];

/// Returns `repetitions` lines of `for x in a,:` after `first`, each one
/// space deeper than the one before it, with a closing parenthesis on a
/// line of its own after every tenth.
fn strayed(first: &str, repetitions: usize) -> String {
    let mut text = String::from(first);
    for level in 0..repetitions {
        text.push_str(&" ".repeat(level + 1));
        text.push_str("for x in a,:\n");
        if level % 10 == 9 {
            text.push_str(")\n");
        }
    }
    text
}

/// Lines inside a bracket that nothing closes come in seven shapes, each read by a test of its own at its place.
///
/// Scenario: the names of the shapes of `INSIDE` are read, in their order.
///
/// Expected behavior:
/// - they are the seven below: a shape added to the list is read by no test until one is written for its place.
#[test]
fn lines_inside_a_bracket_that_nothing_closes_come_in_seven_shapes() {
    let names: Vec<&str> = INSIDE.iter().map(|(name, _, _)| *name).collect();

    assert_eq!(
        names,
        [
            "a space deeper",
            "a form feed before the spaces",
            "a backslash before the spaces",
            "lines ended by a bare carriage return",
            "lines ended by a carriage return and a line feed",
            "a backslash and a bare carriage return",
            "a backslash, a carriage return and a line feed",
        ]
    );
}

/// Lines among parentheses that close late or close nothing come in three shapes, each read by a test of its own at its place.
///
/// Scenario: the names of the shapes of `AMONG` are read, in their order.
///
/// Expected behavior:
/// - they are the three below: a shape added to the list is read by no test until one is written for its place.
#[test]
fn lines_among_parentheses_come_in_three_shapes() {
    let names: Vec<&str> = AMONG.iter().map(|(name, _, _)| *name).collect();

    assert_eq!(
        names,
        [
            "the bracket closed at the end",
            "a parenthesis after every tenth line",
            "a parenthesis among a square bracket's lines",
        ]
    );
}

/// Lines each one space deeper inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 0 of `INSIDE`, "a space deeper": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one space more. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_a_space_deeper_inside_a_bracket_that_nothing_closes_never_end_the_process() {
    assert_capped_and_never_ended_at(&INSIDE[0], FAR);
}

/// Lines with a form feed before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 1 of `INSIDE`, "a form feed before the spaces": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a form feed before its spaces, one more than the line before. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_with_a_form_feed_before_their_spaces_inside_a_bracket_never_end_the_process() {
    assert_capped_and_never_ended_at(&INSIDE[1], FAR);
}

/// Lines with a backslash and a line end before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 2 of `INSIDE`, "a backslash before the spaces": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a backslash and a line end before its spaces, one more than the line before, which the backslash continues into one indentation. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_with_a_backslash_before_their_spaces_inside_a_bracket_never_end_the_process() {
    assert_capped_and_never_ended_at(&INSIDE[2], FAR);
}

/// Lines ended by a bare carriage return inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 3 of `INSIDE`, "lines ended by a bare carriage return": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one space more, each line and the first ended by a bare carriage return. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_ended_by_a_bare_carriage_return_inside_a_bracket_never_end_the_process() {
    assert_capped_and_never_ended_at(&INSIDE[3], FAR);
}

/// Lines ended by a carriage return and a line feed inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 4 of `INSIDE`, "lines ended by a carriage return and a line feed": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one space more, each line and the first ended by a carriage return and a line feed. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_ended_by_a_carriage_return_and_a_line_feed_inside_a_bracket_never_end_the_process() {
    assert_capped_and_never_ended_at(&INSIDE[4], FAR);
}

/// Lines with a backslash and a bare carriage return before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 5 of `INSIDE`, "a backslash and a bare carriage return": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a backslash and a bare carriage return before its spaces, one more than the line before. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_with_a_backslash_and_a_bare_carriage_return_before_their_spaces_never_end_the_process() {
    assert_capped_and_never_ended_at(&INSIDE[5], FAR);
}

/// Lines with a backslash, a carriage return and a line feed before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 6 of `INSIDE`, "a backslash, a carriage return and a line feed": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a backslash, a carriage return and a line feed before its spaces, one more than the line before. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_with_a_backslash_a_carriage_return_and_a_line_feed_before_their_spaces_never_end_the_process()
 {
    assert_capped_and_never_ended_at(&INSIDE[6], FAR);
}

/// Lines inside a bracket that a parenthesis closes after the last of them never end the process.
///
/// Scenario: the shape at place 0 of `AMONG`, "the bracket closed at the end". The text opens with `x = f(` and holds lines of `for x in a,:`, each one space deeper than the one before, and closes the parenthesis after the last: it is well formed, and each line counts 2 for its indentation beside the 4 of the parenthesis, so 2,046 are read (4 + 2 × 2,046 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 2,046 and at 2,047.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 2,046 repetitions it is read with no cap, and at 2,047 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_in_a_bracket_closed_after_the_last_never_end_the_process() {
    assert_capped_and_never_ended_at(&AMONG[0], FAR);
}

/// Lines with a closing parenthesis after every tenth of them never end the process.
///
/// Scenario: the shape at place 1 of `AMONG`, "a parenthesis after every tenth line". The text opens with `x = f(` and holds lines of `for x in a,:`, each one space deeper than the one before, with a closing parenthesis on a line of its own after every tenth line: the first closes the call, the second closes nothing and starts a statement that is not well formed, after which each line weighs 3, so 1,385 are read (3 × 1,365 = 4,095 after the first twenty). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,385 and at 1,386.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,385 repetitions it is read with no cap, and at 1,386 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_with_a_parenthesis_after_every_tenth_never_end_the_process() {
    assert_capped_and_never_ended_at(&AMONG[1], FAR);
}

/// Lines inside a square bracket that no parenthesis among them closes never end the process.
///
/// Scenario: the shape at place 2 of `AMONG`, "a parenthesis among a square bracket's lines". The text opens with `x = f[`, which no parenthesis closes, and holds lines of `for x in a,:`, each one space deeper than the one before, with a closing parenthesis on a line of its own after every tenth line: the bracket weighs 4 and each line 3, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 7,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 7,000 repetitions it is a cap, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is a cap;
/// - the process ends at none of them.
#[test]
fn lines_inside_a_square_bracket_among_parentheses_never_end_the_process() {
    assert_capped_and_never_ended_at(&AMONG[2], FAR);
}
