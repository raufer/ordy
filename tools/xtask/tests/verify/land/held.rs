// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason, on the recorded answers of pull request 83 made by
//! hand one commit nearer `main`, so that its held paths,
//! `.claude/hooks/hook.sh` and `GOVERNANCE.md`, are all that can hold it:
//! how many reads its `## Review` records, and which head the last is of;
//! and the pull request that may land, which touches no held path.

use xtask::finding::Exit;

use super::{MESSAGE, OPEN_BEHIND, answering, assert_edited, assert_may_land};
use crate::fake::{Run, run};

/// The changes that every finding of a held path names.
const CHANGES: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`";

/// The second record line of pull request 83, the follow-up's, as the
/// description's JSON writes it after the first.
const FOLLOW_UP: &str = "\\n- follow-up · xhigh · cap 12 · 2987 lines · head ee08f38cc3 · 29 min · 6 findings: fixed 6, declined 0, deferred 0";

/// Runs `land --check 83` over `case`.
fn checked(case: &str) -> Run {
    run("land --check 83", &answering(case))
}

/// Pull request 83 made by hand one commit nearer `main`; holds that the
/// text changed stands once.
fn assert_nearer() -> String {
    assert_edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0")
}

/// The finding of a held path whose `## Review` holds `count` record lines
/// in the form.
fn too_few(count: usize) -> String {
    format!(
        "{CHANGES}, and the section `## Review` holds {count} record line(s) in the form, where a change to a held path waits for two reads by agents that did not write it. — fix: Have the head `afe4349ab4` read against `REVIEW.md` by an agent that did not write the change and has not read it, and add the line that the read leaves after the others, then run `cargo xtask land --check 83` again."
    )
}

/// The finding of a held path whose last record line is of the head
/// `read`.
fn unread(read: &str) -> String {
    format!(
        "{CHANGES}, and the last record line of the section `## Review` is of the head `{read}`, where `land` judges the head `afe4349ab4`: no read of this head is recorded. — fix: Have the head `afe4349ab4` read against `REVIEW.md` by an agent that did not write the change, and add the line that the read leaves after the others, then run `cargo xtask land --check 83` again: a read of an earlier head does not count."
    )
}

/// One read, though of the head, holds a change to a held path.
///
/// Scenario: the follow-up's record line is taken out of the description,
/// and the first's is made to name the head `afe4349ab4`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that `## Review` holds 1
///   record line, where a held path waits for two reads.
#[test]
fn one_read_of_the_head_holds_a_change_to_a_held_path() {
    let case = assert_edited(&assert_nearer(), FOLLOW_UP, "");
    let case = assert_edited(&case, "head 9f16a8886c", "head afe4349ab4");

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [too_few(1)]);
}

/// Two reads whose last is of an earlier head hold a change to a held
/// path, and so do two whose first alone is of the head.
///
/// Scenario: the description as recorded, whose two record lines are of the
/// heads `9f16a8886c` and `ee08f38cc3`; then, as it was, with the first
/// made to name the head `afe4349ab4`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings;
/// - standard output of each holds exactly the one finding that the last
///   record line is of the head `ee08f38cc3`, and no read of the head is
///   recorded.
#[test]
fn two_reads_whose_last_is_of_an_earlier_head_hold_a_change_to_a_held_path() {
    let first = assert_edited(&assert_nearer(), "head 9f16a8886c", "head afe4349ab4");

    let recorded = checked(&assert_nearer());
    let first = checked(&first);

    for run in [&recorded, &first] {
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(run.out, [unread("ee08f38cc3")]);
    }
}

/// Two reads whose last is of the head let a change to a held path land.
///
/// Scenario: the follow-up's record line is made to name the head
/// `afe4349ab4`, after the first's of `9f16a8886c`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits clean;
/// - standard output is the message that the pull request lands with.
#[test]
fn two_reads_whose_last_is_of_the_head_let_a_change_to_a_held_path_land() {
    let case = assert_edited(&assert_nearer(), "head ee08f38cc3", "head afe4349ab4");

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, MESSAGE);
}

/// One read of an earlier head says both what is missing: a second read,
/// and a read of the head.
///
/// Scenario: the follow-up's record line is taken out of the description,
/// which leaves the first's, of the head `9f16a8886c`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings: that `## Review` holds 1
///   record line, then that the last is of the head `9f16a8886c`.
#[test]
fn one_read_of_an_earlier_head_says_both_what_is_missing() {
    let case = assert_edited(&assert_nearer(), FOLLOW_UP, "");

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [too_few(1), unread("9f16a8886c")]);
}

/// A line that opens as a record and is not in the form is no read.
///
/// Scenario: the follow-up's record line is made to name the head
/// `afe4349ab4` and to say `29 minutes` for `29 min`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly three findings: the fifth reason's, that
///   the line is not in the form; then that `## Review` holds 1 record line
///   in the form; then that the last of those, the first's, is of the head
///   `9f16a8886c`.
#[test]
fn a_line_that_opens_as_a_record_and_is_not_in_the_form_is_no_read() {
    let case = assert_edited(
        &assert_nearer(),
        "head ee08f38cc3 · 29 min",
        "head afe4349ab4 · 29 minutes",
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The section `## Review` holds the line `follow-up · xhigh · cap 12 · 2987 lines · head afe4349ab4 · 29 minutes · 6 findings: fixed 6, declined 0, deferred 0`, which opens as a record and is not in the form that `REVIEW.md` gives. — fix: Write it in that form: `- <first|follow-up> · <depth> · cap <n> · <lines changed> lines · head <commit> · <minutes> min · <n> findings: fixed <a>, declined <b>, deferred <c>`.".to_owned(),
            too_few(1),
            unread("9f16a8886c"),
        ]
    );
}

/// A change that touches no held path lands on one read, of any head.
///
/// Scenario: the pull request that may land, whose files hold no held
/// path, with the follow-up's record line taken out of its description,
/// which leaves the first's, of the head `9f16a8886c`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits clean;
/// - standard output is the message that the pull request lands with.
#[test]
fn a_change_that_touches_no_held_path_lands_on_one_read() {
    let case = assert_edited(&assert_may_land(), FOLLOW_UP, "");

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, MESSAGE);
}

/// A held file moved out of its place is a change to a held path.
///
/// Scenario: the recorded answers of pull request 83, one commit nearer
/// `main`, with `.claude/hooks/hook.sh` renamed to `tools/hook.sh`, and its
/// two record lines as recorded, the last of the head `ee08f38cc3`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that names
///   `.claude/hooks/hook.sh` and `GOVERNANCE.md`, and no read of the head.
#[test]
fn a_held_file_moved_out_of_its_place_is_a_change_to_a_held_path() {
    let case = assert_edited(
        &assert_nearer(),
        "{\"filename\":\".claude/hooks/hook.sh\",\"previous_filename\":null}",
        "{\"filename\":\"tools/hook.sh\",\"previous_filename\":\".claude/hooks/hook.sh\"}",
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [unread("ee08f38cc3")]);
}

/// A list of the changed files that GitHub gives cut short is a finding,
/// beside the held path that the list shows.
///
/// Scenario: the recorded answers of pull request 83, one commit nearer
/// `main`, counting 32 changed files where GitHub lists 31.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly two findings: the 31 listed of the 32
///   files with GitHub's limit, then the held path with no read of the
///   head.
#[test]
fn a_list_of_the_changed_files_cut_short_is_a_finding_beside_the_held_path() {
    let case = assert_edited(
        &assert_nearer(),
        "\"changed_files\":31",
        "\"changed_files\":32",
    );

    let run = checked(&case);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: GitHub lists 31 of the 32 changed files of the pull request, and a held path among the rest cannot be seen. — fix: Split the change into pull requests of fewer files: GitHub lists 3,000 files of a pull request at most.".to_owned(),
            unread("ee08f38cc3"),
        ]
    );
}
