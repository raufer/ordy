// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Found, found};

/// The scanner's report is read as each match with its rule and its span,
/// once, in the stream's order.
///
/// Scenario: a report of four entries, two of them the same rule at the
/// same line, one of them a match of nine lines, with the fields that the
/// scanner writes beside them and the matched text blacked out.
///
/// Expected behavior:
/// - three matches are read, by their first line: the rule
///   `generic-api-key` at line 4, `private-key` from line 12 to line 20,
///   then `github-pat` at line 21, once.
#[test]
fn the_report_is_read_as_each_rule_with_its_span_once() {
    let report = r#"[
        {"RuleID": "github-pat", "StartLine": 21, "EndLine": 21, "Match": "REDACTED", "Secret": "REDACTED", "File": ""},
        {"RuleID": "private-key", "StartLine": 12, "EndLine": 20, "Secret": "REDACTED"},
        {"RuleID": "generic-api-key", "StartLine": 4, "EndLine": 4, "Secret": "REDACTED"},
        {"RuleID": "github-pat", "StartLine": 21, "EndLine": 21, "Secret": "REDACTED"}
    ]"#;
    let spans = |start, end, rule: &str| Found {
        start,
        end,
        rule: rule.to_owned(),
    };

    assert_eq!(
        found(report),
        Ok(vec![
            spans(4, 4, "generic-api-key"),
            spans(12, 20, "private-key"),
            spans(21, 21, "github-pat"),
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
    assert!(found("").is_err_and(|why| why.starts_with("It is not JSON: ")));
    assert_eq!(
        found(r#"{"RuleID": "github-pat", "StartLine": 1, "EndLine": 1}"#),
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
            found(&format!("[{entry}]")),
            Err(refused.to_owned()),
            "{entry}"
        );
    }
    assert_eq!(found("[]"), Ok(Vec::new()));
}
