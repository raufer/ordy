// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Found, handed, of_stream, plain};

/// The scanner's report is read as each match with its rule and its span,
/// once, in the stream's order, by the stream's lines.
///
/// Scenario: a report of four entries, two of them the same rule at the
/// same line, one of them a match of nine lines, with the fields that the
/// scanner writes beside them and the matched text blacked out. Its lines
/// are those of the stream as the scanner is handed it, with an empty line
/// after each line: 7, 23 to 39, and 41.
///
/// Expected behavior:
/// - three matches are read, by their first line of the stream: the rule
///   `generic-api-key` at line 4, `private-key` from line 12 to line 20,
///   then `github-pat` at line 21, once.
#[test]
fn the_report_is_read_as_each_rule_with_its_span_once() {
    let report = r#"[
        {"RuleID": "github-pat", "StartLine": 41, "EndLine": 41, "Match": "REDACTED", "Secret": "REDACTED", "File": ""},
        {"RuleID": "private-key", "StartLine": 23, "EndLine": 39, "Secret": "REDACTED"},
        {"RuleID": "generic-api-key", "StartLine": 7, "EndLine": 7, "Secret": "REDACTED"},
        {"RuleID": "github-pat", "StartLine": 41, "EndLine": 41, "Secret": "REDACTED"}
    ]"#;
    let spans = |start, end, rule: &str| Found {
        start,
        end,
        rule: rule.to_owned(),
    };

    assert_eq!(
        handed(report),
        Ok(vec![
            spans(4, 4, "generic-api-key"),
            spans(12, 20, "private-key"),
            spans(21, 21, "github-pat"),
        ])
    );
}

/// A line that the scanner reports is the stream's line by halving, and
/// the empty line after a line is that line.
///
/// Scenario: the scanner is handed the stream with an empty line after each
/// of its lines, so the stream's line `n` is its line `2n - 1`, and the
/// empty line after it is `2n`. The lines 1 to 6 are mapped; then three
/// matches are read: one that begins and ends on the empty line after the
/// stream's line 2, one that begins on a line and ends on the empty line
/// after the next, and one of several lines that begins on an empty line.
///
/// Expected behavior:
/// - the lines 1 and 2 are the stream's line 1, 3 and 4 its line 2, 5 and 6
///   its line 3;
/// - the match on the empty line alone is at the stream's line 2;
/// - the match from line 5 to the empty line 8 spans the stream's lines 3
///   to 4;
/// - the match from the empty line 10 to line 21 spans the stream's lines 5
///   to 11.
#[test]
fn a_line_that_the_scanner_reports_is_the_stream_s_line_by_halving() {
    let report = r#"[
        {"RuleID": "on-an-empty-line", "StartLine": 4, "EndLine": 4},
        {"RuleID": "ends-on-an-empty-line", "StartLine": 5, "EndLine": 8},
        {"RuleID": "begins-on-an-empty-line", "StartLine": 10, "EndLine": 21}
    ]"#;
    let spans = |start, end, rule: &str| Found {
        start,
        end,
        rule: rule.to_owned(),
    };

    assert_eq!([1, 2, 3, 4, 5, 6].map(of_stream), [1, 1, 2, 2, 3, 3]);
    assert_eq!(
        handed(report),
        Ok(vec![
            spans(2, 2, "on-an-empty-line"),
            spans(3, 4, "ends-on-an-empty-line"),
            spans(5, 11, "begins-on-an-empty-line"),
        ])
    );
}

/// A report that is no list of matches is refused, and so is an entry with
/// no rule or no span.
///
/// Scenario: in turn, an empty text; an object; an entry with no `RuleID`;
/// an entry whose rule is empty; an entry with no `StartLine`; one whose
/// first line is 0; one whose first line is a word; one with no `EndLine`;
/// and one that ends before it opens. Then an empty list.
///
/// Expected behavior:
/// - the empty text is refused as no JSON, and the object as no list;
/// - the entries with no rule are refused in one sentence, those with no
///   first line from 1 in another, and those with no last line at or after
///   the first in a third: a match is never read by its first line alone;
/// - the empty list is read: it holds no match.
#[test]
fn a_report_that_is_no_list_of_matches_is_refused() {
    assert!(handed("").is_err_and(|why| why.starts_with("It is not JSON (")));
    assert_eq!(
        handed(r#"{"RuleID": "github-pat", "StartLine": 1, "EndLine": 1}"#),
        Err("It is no list of matches.".to_owned())
    );
    for (entry, refused) in [
        (
            r#"{"StartLine": 3, "EndLine": 3}"#,
            "A match states no `RuleID`.",
        ),
        (
            r#"{"RuleID": "", "StartLine": 3, "EndLine": 3}"#,
            "A match states no `RuleID`.",
        ),
        (
            r#"{"RuleID": "github-pat", "EndLine": 3}"#,
            "A match states no `StartLine` from 1.",
        ),
        (
            r#"{"RuleID": "github-pat", "StartLine": 0, "EndLine": 3}"#,
            "A match states no `StartLine` from 1.",
        ),
        (
            r#"{"RuleID": "github-pat", "StartLine": "three", "EndLine": 3}"#,
            "A match states no `StartLine` from 1.",
        ),
        (
            r#"{"RuleID": "github-pat", "StartLine": 3}"#,
            "A match states no `EndLine` at or after its `StartLine`.",
        ),
        (
            r#"{"RuleID": "github-pat", "StartLine": 3, "EndLine": 2}"#,
            "A match states no `EndLine` at or after its `StartLine`.",
        ),
    ] {
        assert_eq!(
            handed(&format!("[{entry}]")),
            Err(refused.to_owned()),
            "{entry}"
        );
    }
    assert_eq!(handed("[]"), Ok(Vec::new()));
}

/// The report of the plain scan is read by its own lines, and a text that
/// is no report is refused as the other's is.
///
/// Scenario: a report of one match, from line 12 to line 20, read as the
/// report of the scan in which the scanner was handed the stream plain, and
/// as the report of the scan with the empty lines. Then an object, read as
/// the plain scan's report.
///
/// Expected behavior:
/// - as the plain scan's report, the match spans the stream's lines 12 to
///   20;
/// - as the other's, the same numbers are the stream's lines 6 to 10;
/// - the object is refused as no list of matches.
#[test]
fn the_report_of_the_plain_scan_is_read_by_its_own_lines() {
    let report = r#"[{"RuleID": "private-key", "StartLine": 12, "EndLine": 20}]"#;
    let spans = |start, end| {
        Ok(vec![Found {
            start,
            end,
            rule: "private-key".to_owned(),
        }])
    };

    assert_eq!(plain(report), spans(12, 20));
    assert_eq!(handed(report), spans(6, 10));
    assert_eq!(plain("{}"), Err("It is no list of matches.".to_owned()));
}
