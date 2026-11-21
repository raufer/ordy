// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{LIMIT, lines};

/// A line is long when it holds more than 25,000 bytes, without its line
/// end.
///
/// Scenario: a stream of five lines: one of 25,000 bytes; one of 25,001; an
/// empty one; one of 30,000; and a last line of 25,001 bytes with no line
/// end.
///
/// Expected behavior:
/// - the limit is 25,000;
/// - the lines 2, 4 and 5 are long, and the line of exactly 25,000 bytes is
///   not: a line's end is no byte of the line.
#[test]
fn a_line_is_long_when_it_holds_more_than_twenty_five_thousand_bytes() {
    let stream = [
        "a".repeat(25_000),
        "b".repeat(25_001),
        String::new(),
        "c".repeat(30_000),
        "d".repeat(25_001),
    ]
    .join("\n");

    assert_eq!(LIMIT, 25_000);
    assert_eq!(lines(&stream).into_iter().collect::<Vec<_>>(), [2, 4, 5]);
    assert_eq!(lines("short\nlines\n").len(), 0);
}
