// SPDX-License-Identifier: MIT OR Apache-2.0
//! The edges of the rule that a match is a note when the commit adds no
//! line of it, on the recorded runs of `scanned.rs`: a match of several
//! lines, with the line that opens a key matched by a rule of its own, a
//! key across the end of one of the scanner's pieces, a match that opens
//! far above what the commit adds, a commit with more
//! than one parent, a line that the commit leaves far from its change, the
//! line that git prints above a change, a note beside a finding, and a line
//! that cannot be read.

use xtask::finding::Exit;

use super::scanned::{ASKED, BASE, FIX, PARENT, added, assert_noted, assert_placed, case};
use crate::ci::ask;
use crate::fake::Fake;

/// A match of several lines is a finding when the commit adds any line of
/// it, at the first line that it adds, and the line that opens a key is a
/// finding of its own only where the commit adds that line.
///
/// Scenario: a key of eight lines, in four changes. Its file is added
/// whole. Its body is put where a placeholder stood, between an opening and
/// a closing line that the base holds. Its body and its closing line are
/// added under an opening line that the base holds. Its opening line is
/// removed, and a body is added above the closing line that the base holds.
/// In the last three the match opens on a line that the commit does not
/// add. The scanner reports each key twice: by its own rule, with the
/// key's whole span, and by the configuration's rule, on the opening line
/// alone.
///
/// Expected behavior:
/// - each exits with the finding beside it first: the scanner's own rule,
///   how many lines of the stream the match spans, the commit, and the file
///   and line of the first line of the span that the commit adds: line 1 of
///   the new file; line 2, under the base's opening line; line 3 of the
///   document; and line 1, where the body opens once the opening line is
///   gone;
/// - where the commit adds the opening line, in the new file, that line is
///   a second finding, by the rule of the opening line; in the three others
///   there is no second finding, and the summary holds a note of that rule
///   at the opening line's place, a line that the commit leaves as it was,
///   or removes.
#[test]
fn a_match_of_several_lines_is_a_finding_when_the_commit_adds_any_line_of_it() {
    let opens = "private-key-opening-line";
    for (text, place, lines, commit, second, stands) in [
        (
            include_str!("../../cases/scanned/key-whole.txt"),
            "new.pem:1",
            8,
            "af4528477788",
            Some("new.pem:1"),
            None,
        ),
        (
            include_str!("../../cases/scanned/key-body.txt"),
            "example.pem:2",
            9,
            "df2b927bbc82",
            None,
            Some("`example.pem:1`, a line that the commit `df2b927bbc82` leaves as it was"),
        ),
        (
            include_str!("../../cases/scanned/key-under.txt"),
            "docs/key.md:3",
            8,
            "d83f3388d2ed",
            None,
            Some("`docs/key.md:2`, a line that the commit `d83f3388d2ed` leaves as it was"),
        ),
        (
            include_str!("../../cases/scanned/key-opening.txt"),
            "example.pem:1",
            8,
            "69160aece9df",
            None,
            Some("`example.pem:1`, a line that the commit `69160aece9df` removes"),
        ),
    ] {
        let (run, summary) = assert_placed(text);
        let mut expected = vec![format!(
            "[gitleaks::private-key] {place}: The secret scanner's rule `private-key` matches {lines} lines of what git prints of the commit `{commit}`, and this is the first of them that the commit adds. — fix: {FIX}"
        )];
        expected.extend(second.map(|added_at| added(opens, added_at, commit)));
        let noted = stands.map(|stands| {
            format!("- note: the secret scanner's rule `{opens}` matches {stands}. {BASE}\n")
        });

        assert_eq!(run.exit, Exit::Findings, "{place}");
        assert_eq!(run.out, expected);
        assert_eq!(
            summary.matches("- note: ").count(),
            usize::from(noted.is_some())
        );
        if let Some(note) = noted {
            assert_eq!(summary.matches(&note).count(), 1, "{place}");
        }
    }
}

/// A key that lies across the end of one of the scanner's pieces is found
/// by the rule of its opening line.
///
/// Scenario: two recorded runs. The base holds a long file with no blank
/// line in it, and the change puts a whole key of eight lines near its end,
/// so that the key's opening line stands at byte 124,800 of what git prints
/// of the commit, and at byte 124,950. Given the stream as a file on its
/// standard input, as the job gives it, the scanner reads 100 kB and runs
/// on to byte 125,000, inside the key. Its own rule for a key, which needs
/// the opening line, the body and the closing line, reports nothing of
/// either: under its own rules alone both runs were clean.
///
/// Expected behavior:
/// - in each recorded stream the key's opening line stands at that byte;
/// - each report holds one match, by the rule of the opening line, and none
///   by the scanner's own rule for a key;
/// - each exits with one finding, exactly the line beside it: the opening
///   line, at line 125 of the file, which the commit adds.
#[test]
fn a_key_across_the_end_of_a_piece_is_found_by_the_rule_of_its_opening_line() {
    for (text, at, commit) in [
        (
            include_str!("../../cases/scanned/piece-124800.txt"),
            124_800,
            "99e3e3f8fef2",
        ),
        (
            include_str!("../../cases/scanned/piece-124950.txt"),
            124_950,
            "ca6a68c6defa",
        ),
    ] {
        let (stream, report) = case(text);
        let (run, _) = assert_placed(text);

        assert_eq!(stream.find("+-----BEGIN <made-up> KEY-----"), Some(at));
        assert_eq!(report.matches("\"RuleID\"").count(), 1);
        assert_eq!(
            report
                .matches("\"RuleID\": \"private-key-opening-line\"")
                .count(),
            1
        );
        assert_eq!(run.exit, Exit::Findings, "{at}");
        assert_eq!(
            run.out,
            [added(
                "private-key-opening-line",
                "notes/long.txt:125",
                commit
            )]
        );
    }
}

/// A match that opens far above what the commit adds is a finding, at the
/// first line that the commit adds.
///
/// Scenario: two changes, each recorded with every changed file whole, as
/// the job asks git for the stream. The base's example holds a key's
/// opening line, six lines of instructions, a placeholder and the closing
/// line, and the change puts a body where the placeholder stood. The base
/// holds a key of thirty lines, and the change replaces eight lines in its
/// middle. With three lines around a change, git prints neither opening
/// line, and the scanner reports nothing of either change.
///
/// Expected behavior:
/// - each exits with one finding, exactly the line beside it: the rule, how
///   many lines of the stream the match spans, the commit, and the file and
///   line of the first line of the span that the commit adds: line 8 of the
///   example, under the six lines of instructions, and line 13 of the key,
///   the first of the eight.
#[test]
fn a_match_that_opens_far_above_what_the_commit_adds_is_a_finding_at_the_first_line_added() {
    for (text, place, lines, commit) in [
        (
            include_str!("../../cases/scanned/key-far.txt"),
            "far.pem:8",
            15,
            "91f904ac9ffb",
        ),
        (
            include_str!("../../cases/scanned/key-middle.txt"),
            "real.pem:13",
            40,
            "63c032e39699",
        ),
    ] {
        let (run, _) = assert_placed(text);

        assert_eq!(run.exit, Exit::Findings, "{place}");
        assert_eq!(
            run.out,
            [format!(
                "[gitleaks::private-key] {place}: The secret scanner's rule `private-key` matches {lines} lines of what git prints of the commit `{commit}`, and this is the first of them that the commit adds. — fix: {FIX}"
            )]
        );
    }
}

/// A match on a line that the commit leaves as it was is a note wherever
/// the line stands in the file.
///
/// Scenario: the base holds the token on the first line of a file, and the
/// change edits a line ten lines below it. The stream is recorded with the
/// file whole, as the job asks git for it, so the token's line is printed
/// as a line that the commit leaves, far from the edit.
///
/// Expected behavior:
/// - it exits clean with one note: the file and the line, and that the
///   commit leaves the line as it was.
#[test]
fn a_match_on_a_line_that_the_commit_leaves_far_from_its_change_is_a_note() {
    assert_noted(
        include_str!("../../cases/scanned/far-kept.txt"),
        &[format!(
            "he secret scanner's rule `github-pat` matches `settings.txt:1`, a line that the commit `4be7bae3851e` leaves as it was. {BASE}"
        )],
    );
}

/// A line that only a merge commit brings is a finding at the merge, and a
/// secret that a side branch of the change adds is a finding at the side
/// branch's commit.
///
/// Scenario: a merge commit adds a file with the token that neither of its
/// parents holds: git prints the merge against each parent, and both
/// differences add the line. Then a change whose side branch adds the
/// token, which a merge of the change brings into its main line, and which
/// the merge commit of the pull request carries too.
///
/// Expected behavior:
/// - the first exits with one finding, said once: `merged.txt`, line 1, in
///   the merge commit;
/// - the second exits with one finding: `side.txt`, line 1, in the side
///   branch's own commit. The two merges take the line from a parent that
///   holds it, so neither adds it: each is a note in the summary, under the
///   finding, and the run is red all the same.
#[test]
fn a_line_that_only_a_merge_brings_is_a_finding_and_a_side_branch_s_is_one_at_its_commit() {
    let (invented, _) = assert_placed(include_str!("../../cases/scanned/merge.txt"));
    let (side, summary) = assert_placed(include_str!("../../cases/scanned/side.txt"));

    let finding = added("github-pat", "side.txt:1", "14c7d7326808");
    let taken = |commit: &str| {
        format!(
            "- note: the secret scanner's rule `github-pat` matches `side.txt:1`, a line that the commit `{commit}` takes from a parent of its own, which holds it already. {PARENT}\n"
        )
    };
    assert_eq!(invented.exit, Exit::Findings);
    assert_eq!(
        invented.out,
        [added("github-pat", "merged.txt:1", "822b7529aa1d")]
    );
    assert_eq!((side.exit, side.err), (Exit::Findings, Vec::new()));
    assert_eq!(side.out.as_slice(), std::slice::from_ref(&finding));
    assert_eq!(
        summary,
        format!(
            "The secret scanner matched 1 place(s) that the change adds, each a finding of this run by its commit, its file and its line; the matched text is shown nowhere.\n- {finding}\n{}{}",
            taken("ab8d91d35b10"),
            taken("e34913d5b4cf")
        )
    );
}

/// A line that one parent of a merge holds already is no finding of the
/// merge.
///
/// Scenario: `main` gains a line with the token after a branch parted; the
/// merge commit of the branch's pull request shows the line as added
/// against the branch, and its other parent, the base, holds it. Then a
/// branch that merged `main` across that line and went on.
///
/// Expected behavior:
/// - each exits clean, with one note that is seen: the file, the line and
///   the merge commit that takes the line from a parent, and that the
///   commit that adds it is judged where it stands.
#[test]
fn a_line_that_one_parent_of_a_merge_holds_already_is_no_finding_of_the_merge() {
    for (text, commit) in [
        (
            include_str!("../../cases/scanned/behind.txt"),
            "e1b630e41f2a",
        ),
        (
            include_str!("../../cases/scanned/across.txt"),
            "aca8809cf9f5",
        ),
    ] {
        assert_noted(
            text,
            &[format!(
                "he secret scanner's rule `github-pat` matches `main.txt:1`, a line that the commit `{commit}` takes from a parent of its own, which holds it already. {PARENT}"
            )],
        );
    }
}

/// The line that git prints above a change is a line of the base, and its
/// match is a note.
///
/// Scenario: the base holds the token on the first line of a file. One
/// change edits a line far below it, and git prints the first line after
/// the marks of the change's header. Another change removes the first line
/// and edits far below, so the scanner reports the line removed and the
/// same text above the second change. Both are recorded with three lines
/// around a change: the job asks git for each file whole, where git prints
/// no line above a change, and the tool reads a stream that holds one all
/// the same.
///
/// Expected behavior:
/// - the first exits clean with one note: the file, and that the line
///   stands above a change of the commit, which leaves it as it was;
/// - the second exits clean with two notes: the line that the commit
///   removes, and the line above its second change.
#[test]
fn the_line_that_git_prints_above_a_change_is_a_line_of_the_base() {
    let above = |commit: &str| {
        format!(
            "he secret scanner's rule `github-pat` matches the line of `settings.txt` that git prints above a change of the commit `{commit}`, a line that the commit leaves as it was. {BASE}"
        )
    };

    assert_noted(
        include_str!("../../cases/scanned/above.txt"),
        &[above("4be7bae3851e")],
    );
    assert_noted(
        include_str!("../../cases/scanned/out-and-below.txt"),
        &[
            format!(
                "he secret scanner's rule `github-pat` matches `settings.txt:1`, a line that the commit `160259471d9e` removes. {BASE}"
            ),
            above("160259471d9e"),
        ],
    );
}

/// A note beside a finding leaves the run red.
///
/// Scenario: the base holds the token in `old.txt`. One change takes that
/// line out and adds the token to `new.txt`: the scanner reports the line
/// removed and the line added.
///
/// Expected behavior:
/// - it exits with findings: one, the line that the commit adds;
/// - standard error holds no note and no warning: a run that is red says
///   its findings;
/// - the summary holds the finding and, under it, the note of the line
///   removed.
#[test]
fn a_note_beside_a_finding_leaves_the_run_red() {
    let (run, summary) = assert_placed(include_str!("../../cases/scanned/both.txt"));

    let finding = added("github-pat", "new.txt:1", "1a4ebd85ab40");
    assert_eq!((run.exit, run.err), (Exit::Findings, Vec::new()));
    assert_eq!(run.out.as_slice(), std::slice::from_ref(&finding));
    assert_eq!(
        summary,
        format!(
            "The secret scanner matched 1 place(s) that the change adds, each a finding of this run by its commit, its file and its line; the matched text is shown nowhere.\n- {finding}\n- note: the secret scanner's rule `github-pat` matches `old.txt:1`, a line that the commit `1a4ebd85ab40` removes. {BASE}\n"
        )
    );
}

/// A line inside a change that carries no mark of one is a finding, and a
/// match that opens on a line of the base and runs into it is one too.
///
/// Scenario: a stream written by hand, as no stream of git's is: a change
/// that states three lines, of which the first is left as it was, the
/// second opens with a letter and carries no mark, and the third is marked
/// as left. The report names, in turn, the unmarked line alone; and the
/// three lines as one match.
///
/// Expected behavior:
/// - each exits with one finding, placed at the commit by the line of what
///   git prints of it, line 8, which says that the line carries no mark and
///   is taken for one that the commit adds: it is never a note.
#[test]
fn a_line_inside_a_change_that_carries_no_mark_is_a_finding() {
    let stream = "commit 5555555555555555555555555555555555555555\n\n    a change\n\ndiff --git a/f.txt b/f.txt\n+++ b/f.txt\n@@ -1,3 +1,3 @@\n left as it was\nno mark\n left as it was\n";
    for (start, end) in [(9, 9), (8, 10)] {
        let fake = Fake::clean().with_file("stream.txt", stream).with_file(
            "found.json",
            &format!(r#"[{{"RuleID": "github-pat", "StartLine": {start}, "EndLine": {end}}}]"#),
        );

        let run = ask(&ASKED, &fake);

        assert_eq!(run.exit, Exit::Findings, "{start}");
        assert_eq!(
            run.out,
            [format!(
                "[gitleaks::github-pat] 555555555555:9: The secret scanner's rule `github-pat` matches line 9 of what `git show --text -m 555555555555` prints: a line inside a change that carries no mark of a line added, removed or left, so it is taken for one that the commit adds. — fix: {FIX}"
            )]
        );
    }
}
