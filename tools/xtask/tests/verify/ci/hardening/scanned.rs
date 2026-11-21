// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask scanned` on recorded runs, through the fake machine. A case
//! under `cases/scanned/` holds what git printed of a range of a scratch
//! repository, asked as the job `scan` asks it, and what the pinned scanner
//! reported of that stream on its standard input, from an empty folder. The
//! made-up token that each repository held was put together from two halves
//! when the case was recorded, and its text was taken out of the recorded
//! stream after the scan, so that no file of the tree holds it: the tool
//! reads the lines that the report names, and never their text.

use xtask::finding::Exit;

use crate::ci::ask;
use crate::fake::{Answer, Fake, Run, exits};

/// What every finding of the command gives as its fix.
const FIX: &str = "Take the secret out of service first: it is public from the push on. Then make the change again on a branch whose commits never held it, since a later commit that removes the line leaves the commit that adds it in the change. No file and no comment of the tree makes the scanner pass over it.";

/// What stands in a recorded stream where the token stood.
const TAKEN_OUT: &str = "<the made-up token>";

/// Holds a case as it is read: what git was asked, the stream it printed,
/// and the scanner's report.
struct Case {
    asked: String,
    stream: String,
    report: String,
}

/// Reads a case: under `=== $ <the command line>`, git's exit and what it
/// printed, each NUL written `\0`; under `=== /r/found.json`, the report.
fn case(text: &str) -> Case {
    let (_, sections) = text.split_once("=== ").unwrap_or_default();
    let mut read = Case {
        asked: String::new(),
        stream: String::new(),
        report: String::new(),
    };
    for section in sections.split("\n=== ") {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(asked) = title.strip_prefix("$ ") {
            let (ended, stream) = body.split_once('\n').unwrap_or((body, ""));
            assert_eq!(ended, "exit 0");
            asked.clone_into(&mut read.asked);
            read.stream = format!("{}\n", stream.replace("\\0", "\0"));
        } else if title == "/r/found.json" {
            body.clone_into(&mut read.report);
        }
    }
    assert!(read.stream.contains(TAKEN_OUT) && !read.report.is_empty());
    read
}

/// Runs `scanned` over a case, with a summary to write, and returns the run
/// and the machine. Holds that git was asked once, exactly what the case
/// recorded, and that nothing the run printed or wrote holds the text that
/// stands where the token stood.
fn assert_placed(text: &str) -> (Run, Fake) {
    let case = case(text);
    let range = case.asked.rsplit(' ').next().unwrap_or_default();
    let (from, to) = range.split_once("..").unwrap_or_default();
    let fake = Fake::clean()
        .answering("git log", exits(0, &case.stream))
        .with_file("found.json", &case.report);

    let run = ask(
        &[
            "scanned",
            "--from",
            from,
            "--to",
            to,
            "--report",
            "found.json",
            "--summary",
            "summary.md",
        ],
        &fake,
    );

    assert_eq!(fake.lines("git"), [case.asked.as_str()]);
    let summary = fake.written("summary.md").unwrap_or_default();
    for line in run.out.iter().chain(&run.err).chain([&summary]) {
        assert!(!line.contains(TAKEN_OUT), "{line}");
    }
    (run, fake)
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
/// - it exits with findings;
/// - the four are exactly the lines below, by file: each names the rule,
///   the file's own line, and the commit by twelve characters of its hash;
/// - the summary says how many places the change adds, and holds the four
///   findings under that sentence.
#[test]
fn a_line_that_a_commit_adds_is_a_finding_at_its_file_and_its_line_whatever_the_file() {
    let (run, fake) = assert_placed(include_str!("../../cases/scanned/added.txt"));

    let expected: Vec<String> = [
        "blob.dat:2",
        "config.txt:3",
        "docs/logo.svg:1",
        "package-lock.json:2",
    ]
    .iter()
    .map(|place| {
        format!(
            "[gitleaks::github-pat] {place}: The secret scanner's rule `github-pat` matches this line, which the commit `98b8bc78032e` adds. — fix: {FIX}"
        )
    })
    .collect();
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, expected);
    let listed: Vec<String> = expected.iter().map(|line| format!("- {line}\n")).collect();
    assert_eq!(
        fake.written("summary.md"),
        Some(format!(
            "The secret scanner matched 4 place(s) that the change adds, each a finding of this run by its commit, its file and its line; the matched text is shown nowhere.\n{}",
            listed.concat()
        ))
    );
}

/// A line that only a merge commit brings is a finding at the merge.
///
/// Scenario: a merge commit adds a file with the token that neither of its
/// parents holds. Git prints the merge's diff against each parent, so the
/// scanner reported the line twice, at lines 14 and 36 of the stream.
///
/// Expected behavior:
/// - it exits with one finding, said once: `merged.txt`, line 1, in the
///   merge commit.
#[test]
fn a_line_that_only_a_merge_commit_brings_is_a_finding_at_the_merge() {
    let (run, _) = assert_placed(include_str!("../../cases/scanned/merge.txt"));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[gitleaks::github-pat] merged.txt:1: The secret scanner's rule `github-pat` matches this line, which the commit `a1bdc916cc47` adds. — fix: {FIX}"
        )]
    );
}

/// A token in a commit's message alone is a finding at the commit.
///
/// Scenario: a commit whose files hold no token, and whose message holds it
/// on its third line, the seventh line of what git shows of the commit.
///
/// Expected behavior:
/// - it exits with one finding, placed at the commit by twelve characters
///   of its hash and at line 7, which says how to read that line.
#[test]
fn a_token_in_a_commit_s_message_alone_is_a_finding_at_the_commit() {
    let (run, _) = assert_placed(include_str!("../../cases/scanned/message.txt"));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[gitleaks::github-pat] f3c4f3463647:7: The secret scanner's rule `github-pat` matches line 7 of what `git show --text -m f3c4f3463647` prints: the commit's header or its message. — fix: {FIX}"
        )]
    );
}

/// A file whose name the scanner matches is never named, for any line of
/// it.
///
/// Scenario: a commit adds a file whose name is the token, with the token
/// on its one line too. The scanner reported the two lines of the diff that
/// hold the name, the first of them twice, and the line of the file.
///
/// Expected behavior:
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
            "[gitleaks::github-pat] 267e45d968fe:{line}: The secret scanner's rule `github-pat` matches line {line} of what `git show --text -m 267e45d968fe` prints: {what}. — fix: {FIX}"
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

/// A line that the change removes, or leaves as it was, is a note and no
/// finding, and the note is seen.
///
/// Scenario: the base holds the token on two lines of `old.txt`. The change
/// removes the first, and edits the line beside the second, so git shows
/// the second as a line left as it was. The scanner reported both. The
/// command is asked with a summary to write, as the workflow asks it, and
/// then with none.
///
/// Expected behavior:
/// - it exits clean, with no finding: the lines are the base's, and the
///   change that takes a secret out can pass;
/// - standard error holds exactly the two notes below, each with the
///   commit, the file, its line and what the commit does with it, and after
///   them the same two as warnings for the service to show beside the run,
///   under the title `scan`;
/// - the summary says that nothing the change adds was matched, and holds
///   both notes;
/// - asked with no summary, it prints the two notes alone, and no warning.
#[test]
fn a_line_that_the_change_removes_or_leaves_is_a_note_that_is_seen_and_no_finding() {
    let text = include_str!("../../cases/scanned/removed.txt");
    let (run, fake) = assert_placed(text);

    let tail = "The change does not add it, so it is no finding of this run; if it is a secret, it is in the history already, and is taken out of service whatever this change does.";
    let said = [
        format!(
            "he secret scanner's rule `github-pat` matches `old.txt:10`, a line that the commit `70b33acff57d` leaves as it was. {tail}"
        ),
        format!(
            "he secret scanner's rule `github-pat` matches `old.txt:1`, a line that the commit `70b33acff57d` removes. {tail}"
        ),
    ];
    let notes = [format!("note: t{}", said[0]), format!("note: t{}", said[1])];
    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        run.err,
        [
            notes[0].clone(),
            notes[1].clone(),
            format!("::warning title=scan::T{}", said[0]),
            format!("::warning title=scan::T{}", said[1]),
        ]
    );
    assert_eq!(
        fake.written("summary.md"),
        Some(format!(
            "The secret scanner matched 2 line(s), each one that the change removes or leaves as it was: nothing that the change adds was matched.\n- {}\n- {}\n",
            notes[0], notes[1]
        ))
    );
    let case = case(text);
    let quiet = ask(
        &[
            "scanned",
            "--from",
            "a",
            "--to",
            "b",
            "--report",
            "found.json",
        ],
        &Fake::clean()
            .answering("git log", exits(0, &case.stream))
            .with_file("found.json", &case.report),
    );
    assert_eq!((quiet.exit, quiet.err), (Exit::Clean, notes.to_vec()));
}

/// A report or a stream that cannot be judged is a failed tool, never a
/// pass.
///
/// Scenario: the recorded stream of the commit that adds four files, with,
/// in turn: no report at the path given; a report that is an object; a
/// report of no finding; a report that names line 400 of a stream of 44; a
/// report that names the empty line that ends the stream; and git failing
/// on the range.
///
/// Expected behavior:
/// - each exits as a failed tool, with nothing on standard output;
/// - the first five are failures of `xtask` that open as the sentence
///   beside each;
/// - the last is git's own failure, with what git printed.
#[test]
fn a_report_or_a_stream_that_cannot_be_judged_is_a_failed_tool() {
    let recorded = case(include_str!("../../cases/scanned/added.txt"));
    let args = [
        "scanned",
        "--from",
        "a",
        "--to",
        "b",
        "--report",
        "found.json",
    ];
    let stream = exits(0, &recorded.stream);
    let at = |line: u32| format!(r#"[{{"RuleID": "github-pat", "StartLine": {line}}}]"#);
    for (report, git, opens) in [
        (
            None,
            stream.clone(),
            "tool `xtask` failed: The scanner's report, `found.json`, cannot be read: No such file or directory.",
        ),
        (
            Some("{}".to_owned()),
            stream.clone(),
            "tool `xtask` failed: The scanner's report, `found.json`, cannot be read. It is no list of findings.",
        ),
        (
            Some("[]".to_owned()),
            stream.clone(),
            "tool `xtask` failed: The scanner's report, `found.json`, holds no finding, and `scanned` is asked where the scanner found one.",
        ),
        (
            Some(at(400)),
            stream.clone(),
            "tool `xtask` failed: The scanner's report names line 400 of the stream, and what git prints of `a..b` holds no such line of a commit.",
        ),
        (
            Some(at(1)),
            exits(0, "\ncommit 98b8bc78032ef14a75213b06df4adfcac0efa671\n"),
            "tool `xtask` failed: The scanner's report names line 1 of the stream, and what git prints of `a..b` holds no such line of a commit.",
        ),
        (
            Some(at(21)),
            Answer::Exits(
                128,
                String::new(),
                "fatal: Invalid revision range a..b\n".to_owned(),
            ),
            "tool `git` failed: `git log` failed while the stream of the commits was read. It printed: fatal: Invalid revision range a..b.",
        ),
    ] {
        let mut fake = Fake::clean().answering("git log", git);
        if let Some(report) = &report {
            fake = fake.with_file("found.json", report);
        }

        let run = ask(&args, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{opens}"
        );
        assert_eq!(run.err.len(), 1, "{opens}");
        assert!(run.err[0].starts_with(opens), "{}", run.err[0]);
    }
}

/// A command line of `scanned` that cannot be read is refused.
///
/// Scenario: `scanned` with no argument; with no `--report`; with no
/// `--from`; with `--to` twice; and with each argument that it needs and
/// one more, `--base`, which `plan` takes.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output, and
///   starts no program;
/// - the one with no `--report` says so, and the one with an argument of
///   `plan` says that `scanned` takes no such argument.
#[test]
fn a_command_line_of_scanned_that_cannot_be_read_is_refused() {
    let whole = [
        "scanned",
        "--from",
        "a",
        "--to",
        "b",
        "--report",
        "found.json",
    ];
    let with = |more: &[&'static str]| [&whole[..], more].concat();
    for args in [
        vec!["scanned"],
        whole[..5].to_vec(),
        whole[3..]
            .iter()
            .copied()
            .chain(["scanned"])
            .rev()
            .collect(),
        with(&["--to", "c"]),
        with(&["--base", "main"]),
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
    let lacking = ask(&whole[..5], &Fake::clean());
    let foreign = ask(&with(&["--base", "main"]), &Fake::clean());

    assert!(
        lacking.err[0].starts_with("tool `xtask` failed: `scanned` needs `--report`. — fix: "),
        "{}",
        lacking.err[0]
    );
    assert!(
        foreign.err[0]
            .starts_with("tool `xtask` failed: `scanned` takes no argument `--base`. — fix: "),
        "{}",
        foreign.err[0]
    );
}
