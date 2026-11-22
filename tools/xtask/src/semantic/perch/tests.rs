// SPDX-License-Identifier: MIT OR Apache-2.0
use serde_json::{Value, json};

use super::report::{Unread, read};
use super::{Answer, Asked, BOUNDED, Ruled, judged, outage, percent};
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

/// The recorded report with its `run` changed by `change`.
fn changed(change: impl FnOnce(&mut Value)) -> String {
    let mut report: Value = serde_json::from_str(report()).expect("the report is JSON");
    change(report.get_mut("run").expect("the report holds a run"));
    report.to_string()
}

/// The entry of the list `key` of `run` whose `field` is `named`.
fn entry<'r>(run: &'r mut Value, key: &str, field: &str, named: &str) -> &'r mut Value {
    let list = run.get_mut(key).and_then(Value::as_array_mut);
    let mut entries = list.expect("the run holds the list").iter_mut();
    let found = entries.find(|entry| entry.get(field).and_then(Value::as_str) == Some(named));
    found.expect("the list holds the entry")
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
///   test on line 35, at 83%, in the order of their names;
/// - the rule of files read 1 unit, the file itself, on line 1, at 78%;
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
                        sure: 8300,
                    },
                ],
            },
            Ruled {
                rule: "LANG-X".to_owned(),
                read: 1,
                answers: vec![Answer {
                    unit: "sample/totals.rs".to_owned(),
                    line: 1,
                    sure: 7800,
                }],
            },
        ]
    );
    assert_eq!(scan.requests, 3);
    assert!((scan.cost - 0.000_076_944).abs() < 1e-12, "{}", scan.cost);
}

/// A report is held to the file that was scanned and to its own counts.
///
/// Scenario: the members are the recorded report, read for another file
/// than the one it is of; the report with the count of `TEST-005.outcomes`
/// in `run.coverage` made 3, where `run.broken` lists 2 rows of it; and the
/// report with one row of that rule taken away, the count left at 2.
///
/// Expected behavior:
/// - the report read for `sample/other.rs` is unreadable, and names the
///   file of its rows and the file that was scanned;
/// - the report that counts 3 where 2 rows are listed is unreadable, and
///   names the rule;
/// - the report that lists 1 row where it counts 2 is unreadable alike.
#[test]
fn a_report_is_held_to_the_file_that_was_scanned_and_to_its_own_counts() {
    let counted = changed(|run| {
        let rule = entry(run, "coverage", "name", "TEST-005.outcomes");
        assert_eq!(rule.get("broken"), Some(&json!(2)));
        *rule.get_mut("broken").expect("the rule is counted") = json!(3);
    });
    let dropped = changed(|run| {
        let rows = run.get_mut("broken").and_then(Value::as_array_mut);
        let rows = rows.expect("the run lists its rows");
        let at = rows
            .iter()
            .position(|row| row.get("rule") == Some(&json!("TEST-005.outcomes")));
        rows.remove(at.expect("the rule has a row"));
    });

    assert_eq!(
        read(report(), "sample/other.rs"),
        Err(Unread::Unreadable(
            "`run.broken` holds a row of `sample/totals.rs`, and the scan was of `sample/other.rs`"
                .to_owned()
        ))
    );
    assert_eq!(
        read(&counted, "sample/totals.rs"),
        Err(Unread::Unreadable("`run.coverage` does not count the 2 row(s) that `run.broken` lists of `TEST-005.outcomes`".to_owned()))
    );
    assert_eq!(
        read(&dropped, "sample/totals.rs"),
        Err(Unread::Unreadable("`run.coverage` does not count the 1 row(s) that `run.broken` lists of `TEST-005.outcomes`".to_owned()))
    );
}

/// A probability lies from 0 to 1.
///
/// Scenario: the members are the recorded report with the probability of
/// the row of `LANG-X` made 1, made 1.5, and made -0.1.
///
/// Expected behavior:
/// - at 1, the report reads, and the row is 100%;
/// - at 1.5, the report is unreadable, and names what a row holds;
/// - at -0.1, it is unreadable alike.
#[test]
fn a_probability_lies_from_0_to_1() {
    let at = |probability: Value| {
        changed(|run| {
            let row = entry(run, "broken", "rule", "LANG-X");
            *row.get_mut("broken").expect("the row is answered") = probability;
        })
    };
    let entry =
        "an entry of `run.broken` has no `rule`, `path`, `name`, `line` or a `broken` from 0 to 1";

    let whole = read(&at(json!(1)), "sample/totals.rs").expect("the report reads");
    let sure: Vec<u32> = whole
        .rules
        .iter()
        .filter(|ruled| ruled.rule == "LANG-X")
        .flat_map(|ruled| ruled.answers.iter().map(|answer| answer.sure))
        .collect();
    assert_eq!(sure, [10_000]);
    assert_eq!(
        read(&at(json!(1.5)), "sample/totals.rs"),
        Err(Unread::Unreadable(entry.to_owned()))
    );
    assert_eq!(
        read(&at(json!(-0.1)), "sample/totals.rs"),
        Err(Unread::Unreadable(entry.to_owned()))
    );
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
/// - the unit left unread is unanswered, with its error, and with what the
///   report did answer beside it: 2 rows of one rule and 1 of the other;
/// - the report with no `run.coverage` is unreadable, and names the list;
/// - text that is no JSON is unreadable.
#[test]
fn a_report_that_is_not_whole_gives_no_scan() {
    let error = "System One request failed with HTTP 503 after four attempts";
    let running = changed(|run| *run.get_mut("status").expect("a status") = json!("running"));
    let failed = changed(|run| {
        assert_eq!(run.get("failed"), Some(&json!([])));
        *run.get_mut("failed").expect("a list") = json!([{ "error": error }]);
    });
    let uncovered = changed(|run| {
        let run = run.as_object_mut().expect("the run is a map");
        assert!(run.remove("coverage").is_some());
    });

    assert_eq!(
        read(&running, "sample/totals.rs"),
        Err(Unread::Unreadable(
            "`run.status` is not `complete`".to_owned()
        ))
    );
    let Err(Unread::Unanswered { errors, partial }) = read(&failed, "sample/totals.rs") else {
        panic!("a unit left unread is unanswered");
    };
    assert_eq!(errors, [error]);
    let rows: Vec<(&str, usize)> = partial
        .iter()
        .map(|ruled| (ruled.rule.as_str(), ruled.answers.len()))
        .collect();
    assert_eq!(rows, [("TEST-005.outcomes", 2), ("LANG-X", 1)]);
    assert_eq!(
        read(&uncovered, "sample/totals.rs"),
        Err(Unread::Unreadable("no list `run.coverage`".to_owned()))
    );
    assert!(matches!(
        read("perch: nothing", "sample/totals.rs"),
        Err(Unread::Unreadable(why)) if why.starts_with("it is not JSON (")
    ));
}

/// perch's own words say when the far side did not answer.
///
/// Scenario: the members are what perch 0.5.2 printed last, recorded
/// against a local stand-in for the far side: a refused connection, a `503`
/// and a `429` after its four attempts, a `401`, and a `400`; with a `500`
/// and a `599`, the ends of the range of server errors, a `499` and a
/// `600` just outside it, a `503` that perch gave up on at once, and a
/// refused connection after twelve methods in a row.
///
/// Expected behavior:
/// - the refused connection, in both forms, the `503`, the `429`, the `500`
///   and the `599` are the far side's silence;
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
        "perch: 12 methods in a row could not be read; last error: fetch failed".to_owned(),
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

/// Words that the far side sent back never read as its silence.
///
/// Scenario: the members are lines that perch prints when the far side
/// refuses a request, each with perch's words for an outage inside the
/// body that the far side sent: a `401` whose body holds `fetch failed`; a
/// `401` whose body holds `; last error: fetch failed`; a `400`, after
/// perch's count of failures, whose body quotes a `503` after four
/// attempts; a `400` whose body ends with ` after four attempts`; a `400`
/// whose body is, whole, perch's line for a `503` after four attempts; and
/// a `401` after the count whose body holds `; last error: fetch failed`.
///
/// Expected behavior:
/// - none of the six is the far side's silence.
#[test]
fn words_that_the_far_side_sent_back_never_read_as_its_silence() {
    let counted = "perch: nothing could be read: 4 failed; last error: ";
    for said in [
        "perch: System One request failed with HTTP 401: {\"error\":\"fetch failed\"}".to_owned(),
        "perch: System One request failed with HTTP 401: {\"error\":\"x; last error: fetch failed"
            .to_owned(),
        format!(
            "{counted}System One request failed with HTTP 400: {{\"error\":\"upstream: System One request failed with HTTP 503 after four attempts\"}}"
        ),
        format!(
            "{counted}System One request failed with HTTP 400: upstream gave up after four attempts"
        ),
        format!(
            "{counted}System One request failed with HTTP 400: System One request failed with HTTP 503 after four attempts"
        ),
        format!(
            "{counted}System One request failed with HTTP 401: {{\"m\":\"; last error: fetch failed"
        ),
    ] {
        assert!(!outage(&said), "{said}");
    }
}

/// One unit refused beside units that went unanswered is a failure.
///
/// Scenario: two scans end with exit 0 and the recorded report, in which
/// perch left two units unread: in the first, one with a refused connection
/// and one with a refused key, a `401`; in the second, both with a refused
/// connection.
///
/// Expected behavior:
/// - the first is a failure of `perch`, which gives the count of units and
///   the last error;
/// - the second is unanswered, and keeps what the report did answer: 2
///   rules.
#[test]
fn one_unit_refused_beside_units_that_went_unanswered_is_a_failure() {
    let path = "sample/totals.rs";
    let key = "System One request failed with HTTP 401: {\"error\":\"stand-in\"}";
    let left = |second: &str| {
        let failed = json!([{ "error": "fetch failed" }, { "error": second }]);
        changed(|run| *run.get_mut("failed").expect("a list") = failed)
    };

    let Asked::Failed(failure) = judged(&ended(0, &left(key), ""), path) else {
        panic!("a refused key beside an outage is a failure");
    };
    assert_eq!(failure.tool, "perch");
    assert_eq!(
        failure.message,
        format!("The scan of `sample/totals.rs` left 2 unit(s) unread: {key}.")
    );
    let Asked::Unanswered { why, partial } = judged(&ended(0, &left("fetch failed"), ""), path)
    else {
        panic!("two refused connections are the far side's silence");
    };
    assert_eq!(
        why,
        "The scan of `sample/totals.rs` left 2 unit(s) unread: fetch failed"
    );
    assert_eq!(partial.len(), 2);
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
        Asked::Unanswered {
            why: "The scan of `sample/totals.rs` was ended after 150 s without an answer."
                .to_owned(),
            partial: Vec::new(),
        }
    );
    assert_eq!(
        judged(&ended(1, "", refused), path),
        Asked::Unanswered {
            why: "perch said of `sample/totals.rs`: perch: nothing could be read: 4 failed; last error: fetch failed"
                .to_owned(),
            partial: Vec::new(),
        }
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
        failure.message.starts_with(
            "The report of the scan of `sample/totals.rs` cannot be read: it is not JSON ("
        ),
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

/// The launcher ends the whole group of the scan's processes at the limit.
///
/// Scenario: the program that Node is given to start a scan, as the tool
/// holds it. No test starts a program, so the text is held whole here; a
/// run against a far side that never answers showed it ending perch and
/// what perch had started.
///
/// Expected behavior:
/// - the text is exactly the one below: the scan is started as the leader
///   of a group of its own (`detached:true`), and past the limit the group
///   is ended, by the negative of the leader's id (`-child.pid`), before
///   the launcher exits with 124.
#[test]
fn the_launcher_ends_the_whole_group_of_the_scan_s_processes_at_the_limit() {
    assert_eq!(
        BOUNDED,
        "const{spawn}=require('node:child_process');const[ms,cmd,...args]=process.argv.slice(1);const child=spawn(cmd,args,{stdio:'inherit',detached:true});const timer=setTimeout(()=>{try{process.kill(-child.pid,'SIGKILL')}catch{}process.exit(124)},Number(ms));child.on('exit',code=>{clearTimeout(timer);process.exit(code??1)});child.on('error',()=>process.exit(127));"
    );
}
