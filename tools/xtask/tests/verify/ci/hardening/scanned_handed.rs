// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the form in which the job hands the stream gives, on recorded runs
//! of `scanned.rs` made at the ends of the scanner's pieces. The scanner
//! reads 100,000 bytes and runs on, for at most 25,000 more, to the next
//! run of white space that holds two line ends; handed the stream with an
//! empty line after each of its lines, it ends each piece at a line's end.
//! Each of these cases also keeps what the scanner reported of the stream
//! handed plain, after the case's end. One of them is the canary's own
//! stream. And the lines of a report are held to the stream's at the
//! stream's ends.

use serde_json::Value;
use xtask::finding::Exit;

use super::scanned::{ASKED, FIX, added, assert_placed, assert_well_made};
use crate::ci::ask;
use crate::fake::Fake;

/// The matches of a report, each rule with the lines that it spans; none
/// where the text is no list.
fn matches(report: &str) -> Option<Vec<(String, u64, u64)>> {
    let listed: Vec<Value> = serde_json::from_str(report).ok()?;
    let mut matches: Vec<(String, u64, u64)> = listed
        .iter()
        .map(|entry| {
            let line = |key: &str| entry.get(key).and_then(Value::as_u64).unwrap_or_default();
            let rule = entry.get("RuleID").and_then(Value::as_str);
            (
                rule.unwrap_or_default().to_owned(),
                line("StartLine"),
                line("EndLine"),
            )
        })
        .collect();
    matches.sort();
    Some(matches)
}

/// What the scanner reported of a case's stream handed plain: the part that
/// the case keeps after its end; none where the case keeps no such part.
fn plain(text: &str) -> Option<Vec<(String, u64, u64)>> {
    let report = text
        .split_once("=== the report of the stream handed plain\n")
        .and_then(|(_, rest)| rest.split_once("=== end"))
        .map(|(report, _)| report)?;
    matches(report)
}

/// One match, by its rule and its lines.
fn one(rule: &str, start: u64, end: u64) -> (String, u64, u64) {
    (rule.to_owned(), start, end)
}

/// A match of one line that lies across the end of a piece of the plain
/// stream is found at its own line where the stream is handed with an empty
/// line after each line.
///
/// Scenario: two recorded runs. The base holds a file of 2,030 rows with no
/// empty line, and the change adds one line under them: the token alone,
/// which opens at byte 124,980 of what git prints, and a line `token = …`,
/// which opens at byte 124,985. Handed the stream plain, the scanner reads
/// 100,000 bytes, finds no two line ends in a row in the 25,000 after them,
/// and ends its first piece at byte 125,000, inside the token.
///
/// Expected behavior:
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - in each recorded stream the line opens at that byte, as line 2,042 of
///   the stream, and no two line ends stand in a row between its bytes
///   100,000 and 125,000;
/// - handed plain, the scanner reported no match of either stream: the
///   run would be clean;
/// - handed as the job hands it, the scanner reported one match of each,
///   by its rule of the token, at line 4,083 of what it was handed, which
///   is the stream's line 2,042;
/// - the tool exits with one finding of each, exactly the line beside it:
///   line 2,031 of the file, which the commit adds.
#[test]
fn a_match_of_one_line_across_the_end_of_a_plain_piece_is_found_in_the_form_that_the_job_hands() {
    for (text, mark, at, commit) in [
        (
            include_str!("../../cases/scanned/cut-alone.txt"),
            "+<the made-up token>",
            124_980,
            "875ae1b1e273",
        ),
        (
            include_str!("../../cases/scanned/cut-line.txt"),
            "+token = <the made-up token>",
            124_985,
            "d3a0e278645b",
        ),
    ] {
        let (stream, report) = assert_well_made(text);
        let (run, _) = assert_placed(text);
        let before = stream.get(..at).unwrap_or_default();

        assert_eq!(stream.find(mark), Some(at));
        assert_eq!(before.matches('\n').count() + 1, 2_042);
        assert_eq!(
            stream
                .get(100_000..125_000)
                .map(|part| part.contains("\n\n")),
            Some(false)
        );
        assert_eq!(plain(text), Some(Vec::new()), "{at}");
        assert_eq!(matches(report), Some(vec![one("github-pat", 4_083, 4_083)]));
        assert_eq!(run.exit, Exit::Findings, "{at}");
        assert_eq!(run.out, [added("github-pat", "data/rows.txt:2031", commit)]);
    }
}

/// A key that lies across the end of a piece is found by the rule of its
/// opening line, in the plain stream and in the stream as the job hands it.
///
/// Scenario: three recorded runs of a whole key of eight lines that a
/// change adds. In two, the key's opening line stands at byte 124,800, and
/// at byte 124,950, of what git prints of a long file with no empty line:
/// a piece of the plain stream ends at byte 125,000, inside the key. In the
/// third, the opening line is the line that holds the 100,000th byte of
/// what the scanner is handed, so that a piece ends at the end of that
/// line, with the key's body and its closing line in the next. The
/// scanner's own rule for a key needs all three in one piece.
///
/// Expected behavior:
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - of the first two, handed plain, the scanner reported the opening line
///   alone, by the rule of the opening line; handed as the job hands them,
///   it reported the whole key too, by its own rule, since no piece ends
///   inside the key there;
/// - of the third, handed plain, it reported the whole key and the opening
///   line; handed as the job hands it, the opening line alone: its opening
///   line stands at byte 99,990 of what the scanner is handed;
/// - the tool exits with the findings beside each: the whole key and its
///   opening line at line 125 of the long file, for each of the first two,
///   and the opening line alone at line 1,561 of the rows, for the third.
#[test]
fn a_key_across_the_end_of_a_piece_is_found_by_the_rule_of_its_opening_line() {
    let opens = "private-key-opening-line";
    let whole = |place: &str, commit: &str| {
        format!(
            "[gitleaks::private-key] {place}: The secret scanner's rule `private-key` matches 8 lines of what git prints of the commit `{commit}`, and this is the first of them that the commit adds. — fix: {FIX}"
        )
    };
    for (text, commit) in [
        (
            include_str!("../../cases/scanned/piece-124800.txt"),
            "99e3e3f8fef2",
        ),
        (
            include_str!("../../cases/scanned/piece-124950.txt"),
            "ca6a68c6defa",
        ),
    ] {
        let (_, report) = assert_well_made(text);
        let (run, _) = assert_placed(text);

        assert_eq!(plain(text), Some(vec![one(opens, 136, 136)]));
        assert_eq!(
            matches(report),
            Some(vec![one("private-key", 271, 285), one(opens, 271, 271)])
        );
        assert_eq!(run.exit, Exit::Findings, "{commit}");
        assert_eq!(
            run.out,
            [
                whole("notes/long.txt:125", commit),
                added(opens, "notes/long.txt:125", commit)
            ]
        );
    }
    let text = include_str!("../../cases/scanned/piece-handed.txt");
    let (stream, report) = assert_well_made(text);
    let (run, _) = assert_placed(text);
    let at = stream.find("+-----BEGIN <made-up> KEY-----");
    let before = stream.get(..at.unwrap_or_default()).unwrap_or_default();

    assert_eq!(at.map(|at| at + before.matches('\n').count()), Some(99_990));
    assert_eq!(
        plain(text),
        Some(vec![
            one("private-key", 1_572, 1_579),
            one(opens, 1_572, 1_572)
        ])
    );
    assert_eq!(matches(report), Some(vec![one(opens, 3_143, 3_143)]));
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [added(opens, "data/rows.txt:1561", "247584246ca2")]
    );
}

/// Of the canary's run of token lines, the plain stream loses the one that
/// holds byte 125,000, and the stream with the empty lines loses none.
///
/// Scenario: the recorded run of the canary's own stream, made by the
/// canary's step with a fixed date: under 1,819 rows, 200 lines that each
/// hold the token, each of 42 bytes with its mark and its line end when it
/// was scanned, and the token once more in a file that git calls binary.
/// The scanner at its pin was handed that stream plain, and with an empty
/// line after each line. In the recorded copy the words of the keys' marks
/// are replaced by words of their own length, so that the run opens at the
/// byte at which it opened when the stream was scanned. The tool is asked
/// with the report of the scan with the empty lines alone.
///
/// Expected behavior:
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - the run opens at byte 120,608 of the stream, as its line 1,851, so
///   that byte 125,000 falls in the 105th line of the run, line 1,955;
/// - handed plain, the scanner reported the token 200 times: on every line
///   of the run but line 1,955, and in the binary file;
/// - handed with the empty lines, the scanner reported the token 201
///   times, on every line of the run, by the lines of what it was handed;
/// - the tool exits with 202 findings: the first key's body, the binary
///   file's line, and each of the 200 lines of the run, lines 1,820 to
///   2,019 of the rows.
#[test]
fn of_the_canary_s_run_of_token_lines_the_plain_stream_loses_one_and_the_handed_stream_none() {
    let text = include_str!("../../cases/scanned/canary.txt");
    let (stream, report) = assert_well_made(text);
    let (run, _) = assert_placed(text);
    let opens = stream.find("+<the made-up token>").unwrap_or_default();
    let first = stream
        .get(..opens)
        .map_or(0, |before| before.matches('\n').count() + 1);
    let cut = first + (125_000 - opens) / 42;
    let tokens = |matches: Option<Vec<(String, u64, u64)>>, halved: bool| -> Vec<usize> {
        matches
            .unwrap_or_default()
            .iter()
            .filter(|(rule, _, _)| rule == "github-pat")
            .filter_map(|(_, start, _)| usize::try_from(*start).ok())
            .map(|line| if halved { line.div_ceil(2) } else { line })
            .collect()
    };
    let run_of = |lines: &[usize]| -> Vec<usize> {
        lines
            .iter()
            .copied()
            .filter(|line| (first..first + 200).contains(line))
            .collect()
    };
    let (plainly, handed) = (tokens(plain(text), false), tokens(matches(report), true));

    assert_eq!((opens, first, cut), (120_608, 1_851, 1_955));
    assert_eq!(plainly.len(), 200);
    assert_eq!(
        run_of(&plainly),
        (first..first + 200)
            .filter(|line| *line != cut)
            .collect::<Vec<_>>()
    );
    assert_eq!(handed.len(), 201);
    assert_eq!(run_of(&handed), (first..first + 200).collect::<Vec<_>>());
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out.len(), 202);
    for line in 1_820..=2_019 {
        let finding = added("github-pat", &format!("rows.txt:{line}"), "c6b59e01d269");
        assert!(run.out.contains(&finding), "{line}");
    }
}

/// A match of either scan is a match: the plain scan finds the long key
/// that the scan with the empty lines gets in pieces.
///
/// Scenario: the same recorded run. At the stream's end the canary's commit
/// puts a body of 90 lines under an opening line that the earlier commit
/// holds: lines 2,063 to 2,155 of the stream. With the empty lines, most
/// of the scanner's pieces after its first are some 4,000 bytes, and the
/// key holds more than 7,000. The tool is asked three times: with the report
/// of the scan with the empty lines alone, with the plain scan's alone,
/// and with both.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - with the empty lines, the scanner reported its own rule of a key once,
///   for the first key, and the long key's opening line alone, a line that
///   the commit leaves; handed plain, it reported its own rule twice, the
///   long key from line 2,063 to line 2,155;
/// - with the first report alone, the tool names no line of `under.txt`:
///   the long key's body would pass;
/// - with the plain report alone, it exits with 202 findings, the long key
///   among them at line 2 of `under.txt`, the first line of its 93 that the
///   commit adds, and without the token of line 1,955 of the stream, line
///   1,924 of the rows;
/// - with both, it exits with 203 findings: every line of the run, the
///   binary file's line, and both keys.
#[test]
fn a_match_of_either_scan_is_a_match_and_the_plain_scan_finds_the_long_key_whole() {
    let text = include_str!("../../cases/scanned/canary.txt");
    let (stream, report) = assert_well_made(text);
    let plainly = text
        .split_once("=== the report of the stream handed plain\n")
        .and_then(|(_, rest)| rest.split_once("=== end"))
        .map_or("", |(report, _)| report);
    let keys = |matches: Option<Vec<(String, u64, u64)>>| -> Vec<(u64, u64)> {
        matches
            .unwrap_or_default()
            .into_iter()
            .filter(|(rule, _, _)| rule == "private-key")
            .map(|(_, start, end)| (start, end))
            .collect()
    };
    let asked = |args: &[&str]| {
        let fake = Fake::clean()
            .with_file("stream.txt", stream)
            .with_file("found.json", report)
            .with_file("plain.json", plainly);
        ask(
            &[&["scanned", "--stream", "stream.txt"], args].concat(),
            &fake,
        )
    };
    let long = format!(
        "[gitleaks::private-key] under.txt:2: The secret scanner's rule `private-key` matches 93 lines of what git prints of the commit `c6b59e01d269`, and this is the first of them that the commit adds. — fix: {FIX}"
    );
    let cut = added("github-pat", "rows.txt:1924", "c6b59e01d269");

    let first = asked(&["--report", "found.json"]);
    let second = asked(&["--plain", "plain.json"]);
    let both = asked(&["--report", "found.json", "--plain", "plain.json"]);

    assert_eq!(keys(matches(report)), [(23, 49)]);
    assert_eq!(keys(plain(text)), [(12, 25), (2_063, 2_155)]);
    assert_eq!(first.out.len(), 202);
    assert!(first.out.iter().all(|line| !line.contains("under.txt")));
    assert!(first.out.contains(&cut));
    assert_eq!(second.out.len(), 202);
    assert!(second.out.contains(&long));
    assert!(!second.out.contains(&cut));
    assert_eq!((both.exit, both.out.len()), (Exit::Findings, 203));
    assert!(both.out.contains(&long) && both.out.contains(&cut));
}

/// A canary whose run of token lines has drifted off the cut is found whole
/// by the plain scan: the condition that the canary's step holds is not
/// met.
///
/// Scenario: a recorded run of the canary's stream, made by the canary's
/// script with a commit message 400 bytes longer, on a day of two digits.
/// The run of token lines then opens at byte 121,009 of the stream, so that
/// the plain scan's first piece, of 125,000 bytes, ends one byte into a
/// line of the run, after its mark: that line's token opens the next
/// piece, whole. Beside it, the recorded run of the canary as it is.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - the drifted run opens at that byte, as line 1,851 of its stream, and
///   byte 125,000 stands one byte into its 96th line;
/// - of the drifted stream, the scanner reported the token 201 times with
///   the empty lines and 201 times plain: no fewer, which the canary's step
///   asks of every run (`scan_canary.rs`);
/// - of the canary as it is, 201 times and 200 times: fewer.
#[test]
fn a_canary_whose_run_has_drifted_off_the_cut_is_found_whole_by_the_plain_scan() {
    let tokens = |matches: Option<Vec<(String, u64, u64)>>| -> usize {
        matches
            .unwrap_or_default()
            .iter()
            .filter(|(rule, _, _)| rule == "github-pat")
            .count()
    };
    let counts = |text: &str| {
        (
            tokens(matches(assert_well_made(text).1)),
            tokens(plain(text)),
        )
    };
    let drifted = include_str!("../../cases/scanned/canary-drifted.txt");
    let (stream, _) = assert_well_made(drifted);
    let opens = stream.find("+<the made-up token>").unwrap_or_default();
    let before = stream.get(..opens).unwrap_or_default();

    assert_eq!((opens, before.matches('\n').count() + 1), (121_009, 1_851));
    assert_eq!(
        ((125_000 - opens) / 42 + 1, (125_000 - opens) % 42),
        (96, 1)
    );
    assert_eq!(counts(drifted), (201, 201));
    assert_eq!(
        counts(include_str!("../../cases/scanned/canary.txt")),
        (201, 200)
    );
}

/// A report of the plain scan that holds no match is a failed tool, as the
/// other's is.
///
/// Scenario: `scanned` is asked with the canary's recorded stream, the
/// recorded report of the scan with the empty lines, and a plain scan's
/// report that is an empty list.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - it exits as a failed tool of `xtask`, with nothing on standard output,
///   and names the plain scan's report as one that holds no match: the job
///   gives a report only where its scan found one.
#[test]
fn a_report_of_the_plain_scan_that_holds_no_match_is_a_failed_tool() {
    let (stream, report) = assert_well_made(include_str!("../../cases/scanned/canary.txt"));
    let fake = Fake::clean()
        .with_file("stream.txt", stream)
        .with_file("found.json", report)
        .with_file("plain.json", "[]");

    let run = ask(&[&ASKED[..], &["--plain", "plain.json"]].concat(), &fake);

    assert_eq!((run.exit, run.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(run.err.len(), 1);
    assert!(
        run.err[0].starts_with("tool `xtask` failed: The scanner's report, `plain.json`, holds no match, and `scanned` is asked where the scanner found one."),
        "{}",
        run.err[0]
    );
}

/// A line of the scanner's report is the stream's line at the stream's
/// ends: its first line, its last, a last line with no line end, a match
/// that begins or ends on an empty line, and a match of several lines.
///
/// Scenario: a stream written by hand, of one commit that adds a file of
/// three lines, whose last line carries no line end: 15 lines. Handed with
/// an empty line after each line, its line `n` is the scanner's line `2n -
/// 1`, and the empty line after it is `2n`. The report names, in turn: line
/// 1; line 29; the empty line 26 to the empty line 28; line 25 to line 29;
/// and line 31, which stands after the stream's end.
///
/// Expected behavior:
/// - line 1 is the commit's header: a finding at the commit, by line 1 of
///   what git prints of it;
/// - line 29 is the stream's last line, with no line end: a finding at line
///   3 of the file;
/// - the match from the empty line 26 to the empty line 28 spans the
///   stream's lines 13 and 14: a finding of 2 lines at line 1 of the file;
/// - the match from line 25 to line 29 spans the stream's lines 13 to 15: a
///   finding of 3 lines at line 1 of the file;
/// - line 31 is the stream's line 16, which the stream does not hold: a
///   failed tool that names that line.
#[test]
fn a_line_of_the_report_is_the_stream_s_line_at_the_stream_s_ends() {
    let stream = "commit 5555555555555555555555555555555555555555\nAuthor: A Writer <writer@example.org>\nDate:   Fri Jan 2 03:04:05 2026 +0000\n\n    a file\n\ndiff --git a/f.txt b/f.txt\nnew file mode 100644\nindex 0000000..1111111\n--- /dev/null\n+++ b/f.txt\n@@ -0,0 +1,3 @@\n+one\n+two\n+three";
    let asked = |start: u32, end: u32| {
        let fake = Fake::clean().with_file("stream.txt", stream).with_file(
            "found.json",
            &format!(r#"[{{"RuleID": "github-pat", "StartLine": {start}, "EndLine": {end}}}]"#),
        );
        ask(&ASKED, &fake)
    };
    let several = |lines: u32| {
        format!(
            "[gitleaks::github-pat] f.txt:1: The secret scanner's rule `github-pat` matches {lines} lines of what git prints of the commit `555555555555`, and this is the first of them that the commit adds. — fix: {FIX}"
        )
    };

    assert_eq!(stream.split('\n').count(), 15);
    assert_eq!(
        asked(1, 1).out,
        [format!(
            "[gitleaks::github-pat] 555555555555:1: The secret scanner's rule `github-pat` matches line 1 of what `git show --text -m 555555555555` prints: the commit's header or its message. — fix: {FIX}"
        )]
    );
    assert_eq!(
        asked(29, 29).out,
        [added("github-pat", "f.txt:3", "555555555555")]
    );
    assert_eq!(asked(26, 28).out, [several(2)]);
    assert_eq!(asked(25, 29).out, [several(3)]);
    let past = asked(31, 31);
    assert_eq!((past.exit, past.out), (Exit::ToolFailed, Vec::new()));
    assert_eq!(past.err.len(), 1);
    assert!(
        past.err[0].starts_with("tool `xtask` failed: The scanner's report names line 16 of the stream, and the copy at `stream.txt` holds no such line of a commit."),
        "{}",
        past.err[0]
    );
}
