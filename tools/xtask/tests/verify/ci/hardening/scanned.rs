// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask scanned` on recorded runs, through the fake machine. A case
//! under `cases/scanned/` holds the job's copy of what git printed of a
//! range of a scratch repository, asked as the job `scan` asks it, and what
//! the pinned scanner reported of that stream, handed as the job hands it,
//! with an empty line after each of its lines, as a file on its standard
//! input, from an empty folder: for each match, its rule and the lines that
//! it spans, which are the stream's by halving.
//! The made-up token and the made-up key that the repositories held were
//! put together from pieces when the cases were recorded, and their text
//! was taken out of each recorded stream after the scan, so that no file of
//! the tree holds them: the tool reads the lines that the report names, and
//! never their text.

use xtask::finding::Exit;

use crate::ci::ask;
use crate::fake::{Fake, Run};

/// What every finding of the command gives as its fix.
pub(super) const FIX: &str = "Take the secret out of service first: it is public from the push on. Then make the change again on a branch whose commits never held it, since a later commit that removes the line leaves the commit that adds it in the change. No file and no comment of the tree makes the scanner pass over it.";

/// What a note says of a line of the base.
pub(super) const BASE: &str = "The change does not add it, so it is no finding of this run; if it is a secret, it is in the history already, and is taken out of service whatever this change does.";

/// What a note says of a line that a merge takes from a parent.
pub(super) const PARENT: &str = "The merge does not add it, so it is no finding of the merge: the commit that adds it is judged where it stands, in this change or before it.";

/// What stands in a recorded stream where the secrets stood.
const TAKEN_OUT: [&str; 2] = ["<the made-up token>", "<a line of the made-up key>"];

/// What a clean run says in its summary of `count` matches.
fn none_added(count: usize) -> String {
    format!(
        "The secret scanner matched {count} place(s), none of which the change adds: each is a line that it removes or leaves as it was, or that a merge takes from a parent."
    )
}

/// Holds that a case is well made, with a mark where a secret stood in its
/// stream and a report that is not empty, and returns its two files: the
/// stream's copy, and the scanner's report.
pub(super) fn assert_well_made(text: &str) -> (&str, &str) {
    let (_, rest) = text.split_once("=== stream\n").unwrap_or_default();
    let (stream, rest) = rest.split_once("=== report\n").unwrap_or_default();
    let (report, _) = rest.split_once("=== end").unwrap_or_default();
    assert!(TAKEN_OUT.iter().any(|taken| stream.contains(taken)) && !report.is_empty());
    (stream, report)
}

/// The clean machine with the two files of a case on it.
pub(super) fn machine((stream, report): (&str, &str)) -> Fake {
    Fake::clean()
        .with_file("stream.txt", stream)
        .with_file("found.json", report)
}

/// The command line, with no summary to write.
pub(super) const ASKED: [&str; 5] = [
    "scanned",
    "--stream",
    "stream.txt",
    "--report",
    "found.json",
];

/// Runs `scanned` over a case, with a summary to write, and returns the run
/// and the summary. Holds that the case is well made, that the tool started
/// no program, and that nothing the run printed or wrote holds the text that
/// stands where a secret stood.
pub(super) fn assert_placed(text: &str) -> (Run, String) {
    let fake = machine(assert_well_made(text));

    let run = ask(&[&ASKED[..], &["--summary", "summary.md"]].concat(), &fake);

    assert_eq!(fake.lines(""), Vec::<String>::new());
    let summary = fake.written("summary.md").unwrap_or_default();
    for line in run.out.iter().chain(&run.err).chain([&summary]) {
        for taken in TAKEN_OUT {
            assert!(!line.contains(taken), "{line}");
        }
    }
    (run, summary)
}

/// The line of a finding of one line that a commit adds.
pub(super) fn added(rule: &str, place: &str, commit: &str) -> String {
    format!(
        "[gitleaks::{rule}] {place}: The secret scanner's rule `{rule}` matches this line, which the commit `{commit}` adds. — fix: {FIX}"
    )
}

/// Holds that a case is clean, with exactly `notes`: each on standard
/// error after `note: `, then each as a warning for the service under the
/// title `scan`, and each in the summary under what a clean run says.
pub(super) fn assert_noted(text: &str, notes: &[String]) {
    let (run, summary) = assert_placed(text);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    let mut expected: Vec<String> = notes.iter().map(|note| format!("note: t{note}")).collect();
    expected.extend(
        notes
            .iter()
            .map(|note| format!("::warning title=scan::T{note}")),
    );
    assert_eq!(run.err, expected);
    let listed: Vec<String> = notes
        .iter()
        .map(|note| format!("- note: t{note}\n"))
        .collect();
    assert_eq!(
        summary,
        format!("{}\n{}", none_added(notes.len()), listed.concat())
    );
}

/// A line that a commit adds is a finding at its file and its line, whatever
/// the file.
///
/// Scenario: a commit adds the token to four files: a plain one, on its
/// third line; `docs/logo.svg` and `package-lock.json`, two paths that the
/// scanner's own rules pass over when it is given a tree; and `blob.dat`,
/// which holds a NUL byte and which the commit's own `.gitattributes` marks
/// binary. The scanner, given the stream, reported four lines of it.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - it exits with findings;
/// - the four are exactly the lines below, by file: each names the rule,
///   the file's own line, and the commit by twelve characters of its hash;
/// - the summary says how many places the change adds, and holds the four
///   findings under that sentence.
#[test]
fn a_line_that_a_commit_adds_is_a_finding_at_its_file_and_its_line_whatever_the_file() {
    let (run, summary) = assert_placed(include_str!("../../cases/scanned/added.txt"));

    let expected: Vec<String> = [
        "blob.dat:2",
        "config.txt:3",
        "docs/logo.svg:1",
        "package-lock.json:2",
    ]
    .iter()
    .map(|place| added("github-pat", place, "f3158cfc3caf"))
    .collect();
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, expected);
    let listed: Vec<String> = expected.iter().map(|line| format!("- {line}\n")).collect();
    assert_eq!(
        summary,
        format!(
            "The secret scanner matched 4 place(s) that the change adds, each a finding of this run by its commit, its file and its line; the matched text is shown nowhere.\n{}",
            listed.concat()
        )
    );
}

/// A file's name that git prints in quotes is printed as git gives it.
///
/// Scenario: a commit adds a file whose name holds a backslash, with the
/// token on its first line. Git prints such a name in quotes, with the
/// backslash doubled.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - it exits with one finding, exactly the line below: the name stands in
///   git's quotes, with git's two backslashes, and no `/` stands in for
///   either.
#[test]
fn a_file_s_name_that_git_prints_in_quotes_is_printed_as_git_gives_it() {
    let (run, _) = assert_placed(include_str!("../../cases/scanned/backslash.txt"));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [added("github-pat", r#""dir\\name.txt":1"#, "4dd0a4ce4d14")]
    );
}

/// A token in a commit's message alone is a finding at the commit.
///
/// Scenario: a commit whose files hold no token, and whose message holds it
/// on its third line, the seventh line of what git shows of the commit.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - it exits with one finding, placed at the commit by twelve characters
///   of its hash and at line 7, which says how to read that line.
#[test]
fn a_token_in_a_commit_s_message_alone_is_a_finding_at_the_commit() {
    let (run, _) = assert_placed(include_str!("../../cases/scanned/message.txt"));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[gitleaks::github-pat] 64fd9045815a:7: The secret scanner's rule `github-pat` matches line 7 of what `git show --text -m 64fd9045815a` prints: the commit's header or its message. — fix: {FIX}"
        )]
    );
}

/// A file whose name the scanner matches is never named, for any line of
/// it.
///
/// Scenario: a commit adds a file whose name is the token, with the token
/// on its one line too. The scanner reported the two lines of the diff that
/// hold the name, and the line of the file.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - it exits with three findings, each placed at the commit, by its line
///   in what git prints of the commit: lines 7 and 11, which are no lines of
///   the file, and line 13, the line that the commit adds;
/// - none names the file, whose name is what was matched: the helper holds
///   that the text which stands in the recorded stream where the token
///   stood, in the name as on the line, is printed nowhere.
#[test]
fn a_file_whose_name_the_scanner_matches_is_never_named() {
    let (run, _) = assert_placed(include_str!("../../cases/scanned/name.txt"));

    let at = |line: u32, what: &str| {
        format!(
            "[gitleaks::github-pat] 87ff4a223ccf:{line}: The secret scanner's rule `github-pat` matches line {line} of what `git show --text -m 87ff4a223ccf` prints: {what}. — fix: {FIX}"
        )
    };
    let no_line = "a line of a file's diff that is no line of the file, such as the file's name, which is not repeated here";
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            at(7, no_line),
            at(11, no_line),
            at(
                13,
                "a line that the commit adds to a file whose name the scanner matches too, so the file is not named here"
            ),
        ]
    );
}

/// A line that the change removes, or leaves as it was, is a note that is
/// seen and no finding.
///
/// Scenario: the base holds the token on two lines of `old.txt`. The change
/// removes the first, and edits the line beside the second, so git shows
/// the second as a line left as it was. The scanner reported both. The
/// command is asked with a summary to write, as the workflow asks it, and
/// then with none.
///
/// Expected behavior:
/// - the tool starts no program, and nothing that it prints or writes holds the
///   mark that stands where a secret stood;
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - it exits clean, with no finding: the lines are the base's, and the
///   change that takes a secret out can pass;
/// - standard error holds exactly the two notes below, each with the
///   commit, the file, its line and what the commit does with it, and after
///   them the same two as warnings for the service to show beside the run,
///   under the title `scan`; the summary holds both too;
/// - asked with no summary, it prints the two notes alone, and no warning.
#[test]
fn a_line_that_the_change_removes_or_leaves_is_a_note_that_is_seen_and_no_finding() {
    let text = include_str!("../../cases/scanned/removed.txt");
    let notes = [
        format!(
            "he secret scanner's rule `github-pat` matches `old.txt:10`, a line that the commit `0f7cbc56e351` leaves as it was. {BASE}"
        ),
        format!(
            "he secret scanner's rule `github-pat` matches `old.txt:1`, a line that the commit `0f7cbc56e351` removes. {BASE}"
        ),
    ];

    assert_noted(text, &notes);

    let quiet = ask(&ASKED, &machine(assert_well_made(text)));
    assert_eq!(
        (quiet.exit, quiet.err),
        (
            Exit::Clean,
            vec![
                format!("note: t{}", notes[0]),
                format!("note: t{}", notes[1])
            ]
        )
    );
}

/// A report or a stream that cannot be judged is a failed tool, never a
/// pass.
///
/// Scenario: the recorded stream of the commit that adds four files, with,
/// in turn: no report at the path given; a report that is an object; a
/// report of no match; a match that ends before it opens; a match at line
/// 400 of a stream of 46; a match whose span runs past the stream's end; a
/// match on a line that stands before any commit; and no stream at the path
/// given. Each report names its lines as the scanner does, by what it was
/// handed: the stream's line `n` is its line `2n - 1`.
///
/// Expected behavior:
/// - each case is well made: a mark stands where a secret stood, and its report
///   is not empty;
/// - each exits as a failed tool of `xtask`, with nothing on standard
///   output, and opens as the sentence beside it.
#[test]
fn a_report_or_a_stream_that_cannot_be_judged_is_a_failed_tool() {
    let (stream, _) = assert_well_made(include_str!("../../cases/scanned/added.txt"));
    let spans = |start: u32, end: u32| {
        Some(format!(
            r#"[{{"RuleID": "github-pat", "StartLine": {}, "EndLine": {}}}]"#,
            2 * start - 1,
            2 * end - 1
        ))
    };
    for (report, stream, opens) in [
        (
            None,
            Some(stream),
            "The scanner's report, `found.json`, cannot be read: No such file or directory.",
        ),
        (
            Some("{}".to_owned()),
            Some(stream),
            "The scanner's report, `found.json`, cannot be read. It is no list of matches.",
        ),
        (
            Some("[]".to_owned()),
            Some(stream),
            "The scanner's report, `found.json`, holds no match, and `scanned` is asked where the scanner found one.",
        ),
        (
            spans(30, 29),
            Some(stream),
            "The scanner's report, `found.json`, cannot be read. A match states no `EndLine` at or after its `StartLine`.",
        ),
        (
            spans(400, 400),
            Some(stream),
            "The scanner's report names line 400 of the stream, and the copy at `stream.txt` holds no such line of a commit.",
        ),
        (
            spans(45, 60),
            Some(stream),
            "The scanner's report names line 48 of the stream, and the copy at `stream.txt` holds no such line of a commit.",
        ),
        (
            spans(1, 1),
            Some("\ncommit f3158cfc3caf0000000000000000000000000000\n"),
            "The scanner's report names line 1 of the stream, and the copy at `stream.txt` holds no such line of a commit.",
        ),
        (
            spans(21, 21),
            None,
            "The copy of the stream, `stream.txt`, cannot be read: No such file or directory.",
        ),
    ] {
        let mut fake = Fake::clean();
        if let Some(report) = &report {
            fake = fake.with_file("found.json", report);
        }
        if let Some(stream) = stream {
            fake = fake.with_file("stream.txt", stream);
        }

        let run = ask(&ASKED, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{opens}"
        );
        assert_eq!(run.err.len(), 1, "{opens}");
        assert!(
            run.err[0].starts_with(&format!("tool `xtask` failed: {opens}")),
            "{}",
            run.err[0]
        );
    }
}

/// A command line of `scanned` that cannot be read is refused.
///
/// Scenario: `scanned` with no argument; with no `--stream`; with
/// `--report` twice; and with the stream, the report and one argument more,
/// `--from`, which it took before it read the stream's copy.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output, and
///   starts no program;
/// - the one with no `--stream` says so, and the one with `--from` says
///   that `scanned` takes no such argument.
#[test]
fn a_command_line_of_scanned_that_cannot_be_read_is_refused() {
    let whole = ASKED.to_vec();
    let with = |more: &[&'static str]| [&whole[..], more].concat();
    for args in [
        vec!["scanned"],
        vec!["scanned", "--report", "found.json"],
        with(&["--report", "other.json"]),
        with(&["--from", "main"]),
    ] {
        let fake = Fake::clean();

        let run = ask(&args, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
        assert_eq!(fake.lines(""), Vec::<String>::new(), "{args:?}");
    }
    let lacking = ask(&["scanned", "--report", "found.json"], &Fake::clean());
    let foreign = ask(&with(&["--from", "main"]), &Fake::clean());

    assert!(
        lacking.err[0].starts_with("tool `xtask` failed: `scanned` needs `--stream`. — fix: "),
        "{}",
        lacking.err[0]
    );
    assert!(
        foreign.err[0]
            .starts_with("tool `xtask` failed: `scanned` takes no argument `--from`. — fix: "),
        "{}",
        foreign.err[0]
    );
}
