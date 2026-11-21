// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `cargo xtask scanned` tells the run of the lines of the stream that
//! are longer than the scanner can be relied on in, through the fake
//! machine, on streams written by hand: the scanner cuts a line that runs
//! on past 25,000 bytes, so a match inside such a line may go unfound, and
//! the run names each file that holds one, never what the line holds.

use xtask::finding::Exit;

use super::scanned::added;
use crate::ci::ask;
use crate::fake::{Fake, Run};

/// The commit of the streams, as a person names it.
const COMMIT: &str = "666666666666";

/// What a note says after it names what holds the line.
const HOLDS: &str = " holds a line longer than 25,000 bytes. Inside such a line the secret scanner does not find a match that lies across the end of one of the pieces in which it reads, so this run does not show that the line holds no secret.";

/// The stream of one commit with `message`, which changes `data/wide.json`,
/// leaving `kept`, removing `removed` and adding `added`, and adds one
/// line to `notes.txt`: 21 lines.
fn stream(message: &str, kept: &str, removed: &str, added: &str) -> String {
    format!(
        "commit 6666666666666666666666666666666666666666\nAuthor: A Writer <writer@example.org>\nDate:   Fri Jan 2 03:04:05 2026 +0000\n\n    {message}\n\ndiff --git a/data/wide.json b/data/wide.json\nindex 1111111..2222222 100644\n--- a/data/wide.json\n+++ b/data/wide.json\n@@ -1,2 +1,2 @@\n {kept}\n-{removed}\n+{added}\ndiff --git a/notes.txt b/notes.txt\nnew file mode 100644\nindex 0000000..3333333\n--- /dev/null\n+++ b/notes.txt\n@@ -0,0 +1 @@\n+a note\n"
    )
}

/// Runs `scanned` over `stream` with a summary to write, and with `report`
/// where one is given; returns the run and the summary, if one was written.
fn told(stream: &str, report: Option<&str>) -> (Run, Option<String>) {
    let mut fake = Fake::clean().with_file("stream.txt", stream);
    let mut args = vec![
        "scanned",
        "--stream",
        "stream.txt",
        "--summary",
        "summary.md",
    ];
    if let Some(report) = report {
        fake = fake.with_file("found.json", report);
        args.extend(["--report", "found.json"]);
    }
    let run = ask(&args, &fake);
    (run, fake.written("summary.md"))
}

/// The run is told of each file that holds a line longer than 25,000
/// bytes, and never of what the line holds.
///
/// Scenario: `scanned` is asked with no report, as the job asks it where
/// the scanner ended clean, about two streams. In the first the commit adds
/// a line of 25,000 letters to `data/wide.json`, which with its mark is a
/// line of 25,001 bytes of the stream. In the second the added line holds
/// one letter fewer, so that the stream's line holds exactly 25,000 bytes.
///
/// Expected behavior:
/// - of the first, it exits clean with nothing on standard output; on
///   standard error, the note that names the file, then the same sentence
///   as a warning for the service under the title `scan`; and the summary
///   holds the note as its one line;
/// - nothing that it printed or wrote holds ten letters of the line in a
///   row;
/// - of the second, it exits clean and says nothing, and writes no
///   summary: a line of 25,000 bytes is one that the scanner does not cut.
#[test]
fn the_run_is_told_of_each_file_with_a_line_longer_than_25_000_bytes_never_of_its_content() {
    let note = format!("hat git prints of `data/wide.json`{HOLDS}");

    let (run, summary) = told(&stream("a change", "{}", "[]", &"x".repeat(25_000)), None);
    let (under, nothing) = told(&stream("a change", "{}", "[]", &"x".repeat(24_999)), None);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        run.err,
        [
            format!("note: w{note}"),
            format!("::warning title=scan::W{note}")
        ]
    );
    assert_eq!(summary, Some(format!("- note: w{note}\n")));
    for line in run.err.iter().chain(&summary) {
        assert!(!line.contains("xxxxxxxxxx"), "{}", line.len());
    }
    assert_eq!(
        (under.exit, under.out, under.err, nothing),
        (Exit::Clean, Vec::new(), Vec::new(), None)
    );
}

/// A long line that the commit leaves or removes, and one in its message,
/// are told too, each file once.
///
/// Scenario: `scanned` is asked with no report about a stream in which the
/// commit's message holds a line of 30,000 letters, and `data/wide.json`
/// holds a line of 30,000 letters that the commit leaves and another that
/// it removes; the line that it adds is short.
///
/// Expected behavior:
/// - it exits clean, with two notes: the header or the message of the
///   commit, by the commit's first twelve characters, and the file, once
///   for its two lines.
#[test]
fn a_long_line_that_the_commit_leaves_or_removes_and_one_in_its_message_are_told_too() {
    let wide = "y".repeat(30_000);

    let (run, summary) = told(&stream(&wide, &wide, &wide, "[]"), None);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        summary,
        Some(format!(
            "- note: the header or the message of the commit `{COMMIT}`{HOLDS}\n- note: what git prints of `data/wide.json`{HOLDS}\n"
        ))
    );
    assert_eq!(run.err.len(), 4);
}

/// Beside a match, the run is told of the long line in its summary, and a
/// file whose name the scanner matched is not named for its long line.
///
/// Scenario: a stream in which the commit adds a line of 25,000 letters to
/// `data/wide.json` and a short line to `notes.txt`. First the report names
/// the line added to `notes.txt`, line 21 of the stream and 41 of what the
/// scanner is handed. Then the report names the line of the diff that
/// names `data/wide.json`, line 7 of the stream and 13 of what the scanner
/// is handed.
///
/// Expected behavior:
/// - the first exits with one finding, the line of `notes.txt`; standard
///   error holds no note, since a run that is red says its findings; and
///   the summary holds the finding and, under it, the note that names
///   `data/wide.json`;
/// - the second exits with one finding, at the commit, and its summary's
///   note of the long line names the commit and not the file, whose name
///   the scanner matched.
#[test]
fn beside_a_match_the_run_is_told_of_the_long_line_in_its_summary() {
    let text = stream("a change", "{}", "[]", &"x".repeat(25_000));
    let report = |line: u32| {
        format!(r#"[{{"RuleID": "github-pat", "StartLine": {line}, "EndLine": {line}}}]"#)
    };

    let (run, summary) = told(&text, Some(&report(41)));
    let (named, unnamed) = told(&text, Some(&report(13)));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [added("github-pat", "notes.txt:1", COMMIT)]);
    assert_eq!(run.err, Vec::<String>::new());
    assert_eq!(
        summary,
        Some(format!(
            "The secret scanner matched 1 place(s) that the change adds, each a finding of this run by its commit, its file and its line; the matched text is shown nowhere.\n- {}\n- note: what git prints of `data/wide.json`{HOLDS}\n",
            added("github-pat", "notes.txt:1", COMMIT)
        ))
    );
    assert_eq!(named.exit, Exit::Findings);
    assert_eq!(named.out.len(), 1);
    let unnamed = unnamed.unwrap_or_default();
    assert_eq!(unnamed.matches("data/wide.json").count(), 0, "{unnamed}");
    assert!(
        unnamed.ends_with(&format!(
            "- note: what git prints of a file of the commit `{COMMIT}`, whose name the scanner matches,{HOLDS}\n"
        )),
        "{unnamed}"
    );
}
