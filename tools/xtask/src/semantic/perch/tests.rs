// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Answer, Asked, Ruled, Unread, judged, outage, percent, read};
use crate::system::Output;

/// What perch printed for a view of one file under two rules, as recorded.
const RECORDED: &str = include_str!("../../../tests/verify/cases/semantic/report.txt");

/// The report of the recorded case: what follows the line of its command.
fn report() -> &'static str {
    let scan = RECORDED
        .split("\n=== ")
        .find(|section| section.starts_with("/p/node_modules/.bin/perch scan "))
        .expect("the case holds the command");
    scan.split_once('\n').expect("the command has output").1
}

/// A program that ended with `code` after printing `stdout` and `stderr`.
fn ended(code: i32, stdout: &str, stderr: &str) -> Output {
    Output {
        code: Some(code),
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
    }
}

/// A recorded report gives each rule's count and each unit's answer.
///
/// Scenario: the recorded case is a real scan of `sample/totals.rs` under a
/// rule of tests and a rule of whole files; its report is read for that
/// file.
///
/// Expected behavior:
/// - the rule of tests read 2 units: the test on line 18, at 14%, and the
///   test on line 35, at 87%, in the order of their names;
/// - the rule of files read 1 unit, the file itself, on line 1, at 74%;
/// - the scan made 3 requests;
/// - its cost is the report's, 0.000076944 dollars.
#[test]
fn a_recorded_report_gives_each_rule_s_count_and_each_unit_s_answer() {
    let scan = read(report(), "sample/totals.rs").expect("the report reads");

    assert_eq!(
        scan.rules,
        [
            Ruled {
                rule: "TEST-005.outcomes".to_owned(),
                read: 2,
                answers: vec![
                    Answer {
                        unit: "a_total_adds_every_line".to_owned(),
                        line: 18,
                        sure: 1400,
                    },
                    Answer {
                        unit: "a_total_of_no_lines_is_zero".to_owned(),
                        line: 35,
                        sure: 8700,
                    },
                ],
            },
            Ruled {
                rule: "LANG-X".to_owned(),
                read: 1,
                answers: vec![Answer {
                    unit: "sample/totals.rs".to_owned(),
                    line: 1,
                    sure: 7400,
                }],
            },
        ]
    );
    assert_eq!(scan.requests, 3);
    assert!((scan.cost - 0.000_076_944).abs() < 1e-12, "{}", scan.cost);
}

/// An answer about another file of the view is left out.
///
/// Scenario: the recorded report, whose every answer is about
/// `sample/totals.rs`, is read for another file, `sample/other.rs`.
///
/// Expected behavior:
/// - each rule keeps its count, 2 and 1, and holds no answer.
#[test]
fn an_answer_about_another_file_of_the_view_is_left_out() {
    let scan = read(report(), "sample/other.rs").expect("the report reads");

    let counted: Vec<(u32, usize)> = scan
        .rules
        .iter()
        .map(|ruled| (ruled.read, ruled.answers.len()))
        .collect();
    assert_eq!(counted, [(2, 0), (1, 0)]);
}

/// A report that is not whole gives no scan.
///
/// Scenario: the members are the recorded report with one thing changed:
/// its `run.status` made `running`; one unit left unread, under
/// `run.failed`, with perch's own error for it; its list `run.coverage`
/// taken away; and, beside them, text that is no JSON.
///
/// Expected behavior:
/// - a status that is not `complete` is unreadable, and says so;
/// - the unit left unread is unanswered, with its error;
/// - the report with no `run.coverage` is unreadable, and names the list;
/// - text that is no JSON is unreadable.
#[test]
fn a_report_that_is_not_whole_gives_no_scan() {
    let report = report();
    assert!(report.contains("\"status\": \"complete\""));
    assert!(report.contains("\"failed\": []"));
    assert!(report.contains("\"coverage\": ["));

    let running = report.replace("\"status\": \"complete\"", "\"status\": \"running\"");
    let failed = report.replace(
        "\"failed\": []",
        "\"failed\": [{\"error\": \"System One request failed with HTTP 503 after four attempts\"}]",
    );
    let uncovered = report.replace("\"coverage\": [", "\"covered\": [");

    assert_eq!(
        read(&running, "sample/totals.rs"),
        Err(Unread::Unreadable(
            "`run.status` is not `complete`".to_owned()
        ))
    );
    assert_eq!(
        read(&failed, "sample/totals.rs"),
        Err(Unread::Unanswered(vec![
            "System One request failed with HTTP 503 after four attempts".to_owned()
        ]))
    );
    assert_eq!(
        read(&uncovered, "sample/totals.rs"),
        Err(Unread::Unreadable("no list `run.coverage`".to_owned()))
    );
    assert!(matches!(
        read("perch: nothing", "sample/totals.rs"),
        Err(Unread::Unreadable(_))
    ));
}

/// perch's own words say when the far side did not answer.
///
/// Scenario: the members are what perch 0.5.2 printed last, recorded
/// against a local stand-in for the far side: a refused connection, a `503`
/// and a `429` after its four attempts, a `401`, and a `400`; with a `500`
/// and a `599`, the ends of the range of server errors, a `499` and a
/// `600` just outside it, and a `503` that perch gave up on at once.
///
/// Expected behavior:
/// - the refused connection, the `503`, the `429`, the `500` and the `599`
///   are the far side's silence;
/// - the `401`, the `400`, the `499`, the `600` and the `503` with no four
///   attempts are not.
#[test]
fn perch_s_own_words_say_when_the_far_side_did_not_answer() {
    let after = |status: u32| {
        format!(
            "perch: nothing could be read: 4 failed; last error: System One request failed with HTTP {status} after four attempts"
        )
    };
    for said in [
        "perch: nothing could be read: 4 failed; last error: fetch failed".to_owned(),
        after(503),
        after(429),
        after(500),
        after(599),
    ] {
        assert!(outage(&said), "{said}");
    }
    for said in [
        "perch: System One request failed with HTTP 401: {\"error\":{\"message\":\"stand-in\",\"type\":\"server_error\"}}".to_owned(),
        "perch: nothing could be read: 4 failed; last error: System One request failed with HTTP 400: {\"error\":{\"message\":\"stand-in\",\"type\":\"server_error\"}}".to_owned(),
        after(499),
        after(600),
        "perch: System One request failed with HTTP 503: gone".to_owned(),
    ] {
        assert!(!outage(&said), "{said}");
    }
}

/// How a scan ended says whether it answered, went unanswered or failed.
///
/// Scenario: five scans of `sample/totals.rs` end: with exit 0 and the
/// recorded report; with exit 124, the launcher's own, and nothing printed;
/// with exit 1 and perch's words for a refused connection; with exit 1 and
/// its words for a refused key; and with exit 0 and text that is no report.
///
/// Expected behavior:
/// - the first is answered, with 2 rules;
/// - the second is unanswered, and says that the scan was ended after 150 s;
/// - the third is unanswered, and gives perch's words;
/// - the fourth is a failure of `perch`, which gives the exit and perch's
///   words;
/// - the fifth is a failure of `perch`, of a report that cannot be read.
#[test]
fn how_a_scan_ended_says_whether_it_answered_went_unanswered_or_failed() {
    let path = "sample/totals.rs";
    let refused = "perch: nothing could be read: 4 failed; last error: fetch failed\n";
    let key = "perch: System One request failed with HTTP 401: {\"error\":{\"message\":\"stand-in\",\"type\":\"server_error\"}}\n";

    let Asked::Answered(scan) = judged(&ended(0, report(), ""), path) else {
        panic!("the recorded report is an answer");
    };
    assert_eq!(scan.rules.len(), 2);
    assert_eq!(
        judged(&ended(124, "", ""), path),
        Asked::Unanswered(
            "The scan of `sample/totals.rs` was ended after 150 s without an answer.".to_owned()
        )
    );
    assert_eq!(
        judged(&ended(1, "", refused), path),
        Asked::Unanswered(
            "perch said of `sample/totals.rs`: perch: nothing could be read: 4 failed; last error: fetch failed"
                .to_owned()
        )
    );
    let Asked::Failed(failure) = judged(&ended(1, "", key), path) else {
        panic!("a refused key is a failure");
    };
    assert_eq!(failure.tool, "perch");
    assert!(
        failure.message.starts_with(
            "The scan of `sample/totals.rs` ended with exit 1. It printed: perch: System One request failed with HTTP 401"
        ),
        "{}",
        failure.message
    );
    let Asked::Failed(failure) = judged(&ended(0, "not a report", ""), path) else {
        panic!("text that is no report is a failure");
    };
    assert!(
        failure
            .message
            .starts_with("The report of the scan of `sample/totals.rs` cannot be read: no JSON"),
        "{}",
        failure.message
    );
}

/// Hundredths of a percent round to the nearest whole percentage.
///
/// Scenario: the percentage is asked of 0, of 49 and 50 hundredths, of
/// 8449 and 8450, and of 10000.
///
/// Expected behavior:
/// - 0 and 49 give 0, and 50 gives 1;
/// - 8449 gives 84, and 8450 gives 85;
/// - 10000 gives 100.
#[test]
fn hundredths_of_a_percent_round_to_the_nearest_whole_percentage() {
    assert_eq!(
        [0, 49, 50, 8449, 8450, 10_000].map(percent),
        [0, 0, 1, 84, 85, 100]
    );
}
