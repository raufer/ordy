// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lines inside a bracket that the parser reads as blocks where it takes
//! the bracket for unclosed: a test for each shape, each reading its shape
//! by its place in [`INSIDE`] or [`AMONG`], so that no test grows with the
//! lists, and a test that holds each list, so that a shape added owes a test
//! of its own. Each line stands one space deeper than the one before, so a
//! text grows with the square of its repetitions, and the text of [`FAR`]
//! repetitions is about 50 megabytes: one reading of it is a test's own;
//! the bracket closed at the end is read far past the bound at
//! [`CLOSED_FAR`]. A shape left out whole answers one cap, and nothing read
//! at or after its line.

use super::shapes::{FAR, Shape, assert_capped_and_never_ended_at, deeper};

/// How many tests read the shapes of [`INSIDE`], and of [`AMONG`]: the test
/// of place `p` reads each shape whose place leaves `p` when divided by
/// it, so that a shape added is read by a test before it has one of its
/// own.
const TESTS: (usize, usize) = (7, 3);

/// Asserts of each of `shapes` whose place is `place`, or a multiple of
/// `tests` past it, what [`assert_capped_and_never_ended_at`] asserts at
/// [`FAR`] repetitions.
fn assert_each_from(shapes: &[Shape], place: usize, tests: usize) {
    for shape in shapes.iter().skip(place).step_by(tests) {
        assert_capped_and_never_ended_at(shape, FAR);
    }
}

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

/// The shape of lines inside a bracket that nothing closes, each line a
/// tab deeper: beside [`INSIDE`], which holds the seven shapes that one test
/// read before it was split.
const TABBED: Shape = ("a tab deeper", 1_364, |n| format!("x = f(\n{}", tabbed(n)));

/// How many repetitions of the first shape of [`AMONG`], the bracket
/// closed at the end, are read far past the bound: fewer than [`FAR`],
/// since this shape alone is read to its end after its cap. Its last line,
/// the closing parenthesis, stands at the top where a later statement could
/// start, so the scan reads the rest of the text through the lexer, about
/// 32 megabytes here. A reading with no cap ends the process from 6,150
/// repetitions on the machine where it was measured, and answers at 6,100;
/// 8,000 stand 30% past that, so that a build whose frames are up to 23%
/// smaller (1 − 6,150 / 8,000) still overflows with no cap. The test does
/// not rest on that margin: a capped reading is judged by its answer, one
/// cap and nothing read at or after its line, whatever the stack holds.
const CLOSED_FAR: usize = 8_000;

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

/// Returns `repetitions` lines of `for x in a,:`, each indented by one tab
/// more than the one before it.
fn tabbed(repetitions: usize) -> String {
    let mut text = String::new();
    for level in 0..repetitions {
        text.push_str(&"\t".repeat(level + 1));
        text.push_str("for x in a,:\n");
    }
    text
}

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
/// - they are the seven below, in the order of the tests named for them: a shape added is read by the test of the place that it leaves when divided by seven, and this test fails until it has a test of its own.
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
/// - they are the three below, in the order of the tests named for them: a shape added is read by the test of the place that it leaves when divided by three, and this test fails until it has a test of its own.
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
/// Scenario: the shape at place 0 of `INSIDE`, "a space deeper": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one space more. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_a_space_deeper_inside_a_bracket_that_nothing_closes_never_end_the_process() {
    assert_each_from(&INSIDE, 0, TESTS.0);
}

/// Lines with a form feed before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 1 of `INSIDE`, "a form feed before the spaces": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a form feed before its spaces, one more than the line before. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_with_a_form_feed_before_their_spaces_inside_a_bracket_never_end_the_process() {
    assert_each_from(&INSIDE, 1, TESTS.0);
}

/// Lines with a backslash and a line end before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 2 of `INSIDE`, "a backslash before the spaces": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a backslash and a line end before its spaces, one more than the line before, which the backslash continues into one indentation. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_with_a_backslash_before_their_spaces_inside_a_bracket_never_end_the_process() {
    assert_each_from(&INSIDE, 2, TESTS.0);
}

/// Lines ended by a bare carriage return inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 3 of `INSIDE`, "lines ended by a bare carriage return": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one space more, each line and the first ended by a bare carriage return. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_ended_by_a_bare_carriage_return_inside_a_bracket_never_end_the_process() {
    assert_each_from(&INSIDE, 3, TESTS.0);
}

/// Lines ended by a carriage return and a line feed inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 4 of `INSIDE`, "lines ended by a carriage return and a line feed": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one space more, each line and the first ended by a carriage return and a line feed. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_ended_by_a_carriage_return_and_a_line_feed_inside_a_bracket_never_end_the_process() {
    assert_each_from(&INSIDE, 4, TESTS.0);
}

/// Lines with a backslash and a bare carriage return before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 5 of `INSIDE`, "a backslash and a bare carriage return": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a backslash and a bare carriage return before its spaces, one more than the line before. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_with_a_backslash_and_a_bare_carriage_return_before_their_spaces_never_end_the_process() {
    assert_each_from(&INSIDE, 5, TESTS.0);
}

/// Lines with a backslash, a carriage return and a line feed before their spaces inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape at place 6 of `INSIDE`, "a backslash, a carriage return and a line feed": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by a backslash, a carriage return and a line feed before its spaces, one more than the line before. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape seven places further on in `INSIDE`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_with_a_backslash_a_carriage_return_and_a_line_feed_before_their_spaces_never_end_the_process()
 {
    assert_each_from(&INSIDE, 6, TESTS.0);
}

/// Lines a tab deeper inside a bracket that nothing closes never end the process.
///
/// Scenario: the shape `TABBED`, "a tab deeper": the text opens with `x = f(`, which nothing closes, and then holds lines of `for x in a,:`, each a block deeper than the one before in the parser's reading, by one tab more. The parenthesis weighs 4 and each line 3, its indentation and its colon, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_a_tab_deeper_inside_a_bracket_that_nothing_closes_never_end_the_process() {
    assert_capped_and_never_ended_at(&TABBED, FAR);
}

/// Lines inside a bracket that a parenthesis closes after the last of them never end the process.
///
/// Scenario: the shape at place 0 of `AMONG`, "the bracket closed at the end". The text opens with `x = f(` and holds lines of `for x in a,:`, each one space deeper than the one before, and closes the parenthesis after the last: it is well formed, and each line counts 2 for its indentation beside the 4 of the parenthesis, so 2,046 are read (4 + 2 × 2,046 = 4,096). It is read from a thread of 1 MiB at 8,000 repetitions, `CLOSED_FAR`, at none, at 2,046 and at 2,047. With it the test reads each shape three places further on in `AMONG`, at 10,000, of which there is none.
///
/// Expected behavior:
/// - at 8,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 2,046 repetitions it is read with no cap, and at 2,047 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_in_a_bracket_closed_after_the_last_never_end_the_process() {
    if let Some(closed) = AMONG.first() {
        assert_capped_and_never_ended_at(closed, CLOSED_FAR);
    }
    assert_each_from(&AMONG, TESTS.1, TESTS.1);
}

/// Lines with a closing parenthesis after every tenth of them never end the process.
///
/// Scenario: the shape at place 1 of `AMONG`, "a parenthesis after every tenth line". The text opens with `x = f(` and holds lines of `for x in a,:`, each one space deeper than the one before, with a closing parenthesis on a line of its own after every tenth line: the first closes the call, the second closes nothing and starts a statement that is not well formed, after which each line weighs 3, so 1,385 are read (3 × 1,365 = 4,095 after the first twenty). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,385 and at 1,386. With it the test reads each shape three places further on in `AMONG`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,385 repetitions it is read with no cap, and at 1,386 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_with_a_parenthesis_after_every_tenth_never_end_the_process() {
    assert_each_from(&AMONG, 1, TESTS.1);
}

/// Lines inside a square bracket that no parenthesis among them closes never end the process.
///
/// Scenario: the shape at place 2 of `AMONG`, "a parenthesis among a square bracket's lines". The text opens with `x = f[`, which no parenthesis closes, and holds lines of `for x in a,:`, each one space deeper than the one before, with a closing parenthesis on a line of its own after every tenth line: the bracket weighs 4 and each line 3, so 1,364 are read (4 + 3 × 1,364 = 4,096). It is read from a thread of 1 MiB at 10,000 repetitions, at none, at 1,364 and at 1,365. With it the test reads each shape three places further on in `AMONG`, of which there is none.
///
/// Expected behavior:
/// - at 10,000 repetitions it is left out whole, and at none it is read with no cap;
/// - at 1,364 repetitions it is read with no cap, and at 1,365 it is left out whole;
/// - the process ends at none of them.
#[test]
fn lines_inside_a_square_bracket_among_parentheses_never_end_the_process() {
    assert_each_from(&AMONG, 2, TESTS.1);
}
