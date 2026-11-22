// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason, on the recorded answers of pull request 83 made by
//! hand one commit nearer `main`, so that its held paths,
//! `.claude/hooks/hook.sh` and `GOVERNANCE.md`, are all that hold it: who
//! may approve it, in
//! which form `main`'s file of code owners names that one, and which
//! approval counts.

use xtask::finding::Exit;

use super::{HEAD, MESSAGE, OPEN_BEHIND, answering, assert_edited, owning};
use crate::fake::{Run, run};

/// The line that names the reviews' fields, and the empty answer after it.
const NO_REVIEWS: &str = "--jq .[]|{login:.user.login,state,commit_id}\n\n";

/// The changes that every finding of this file names.
const CHANGES: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`";

/// The finding of a held path that the owner `@maintainer` of
/// `.github/CODEOWNERS` did not approve.
const UNAPPROVED: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`, and its code owner `@maintainer`, whom `.github/CODEOWNERS` names, approved no review of its head `afe4349ab4`. — fix: Ask `@maintainer` to review the head and approve it, then run `cargo xtask land --check 83` again: an approval of an earlier head does not count.";

/// The finding of a held path where `main` holds no file of code owners.
const NO_FILE: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh` and `GOVERNANCE.md`, and `main`'s tip holds no file of code owners, so no code owner can approve it. — fix: Leave it to the maintainer to merge by hand after an independent read: `land` lands a change to a held path once a file of code owners is on `main` and its owner approves the head.";

/// The file of code owners that names one user on two lines, in two
/// spellings, beside a comment.
const OWNERS: &str =
    "# Who approves a held path.\n* @maintainer\n/docs/ @Maintainer # the same user\n";

/// The file of code owners that this tree commits.
const COMMITTED: &str = include_str!("../../../../../.github/CODEOWNERS");

/// Runs `land --check 83` over pull request 83 one commit nearer `main`,
/// whose tip holds each file of code owners of `owners`, as `(path, text)`,
/// and whose reviews are `reviews`, each as `(login, state, commit)`; holds
/// that each text changed stands once.
fn assert_judged(owners: &[(&str, &str)], reviews: &[(&str, &str, Option<&str>)]) -> Run {
    let case = assert_edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let lines: Vec<String> = reviews
        .iter()
        .map(|(login, state, commit)| {
            let commit = commit.map_or_else(|| "null".to_owned(), |sha| format!("\"{sha}\""));
            format!("{{\"commit_id\":{commit},\"login\":\"{login}\",\"state\":\"{state}\"}}\n")
        })
        .collect();
    let case = assert_edited(
        &case,
        NO_REVIEWS,
        &format!(
            "--jq .[]|{{login:.user.login,state,commit_id}}\n{}",
            lines.concat()
        ),
    );
    run("land --check 83", &owning(answering(&case), owners))
}

/// The owner's approval of the head lets a change to a held path land,
/// whatever the case of the login.
///
/// Scenario: `main`'s `.github/CODEOWNERS` names `@maintainer` on both of
/// its lines, once as `@Maintainer`, beside a comment, and the one review
/// is `Maintainer`'s approval of the head.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits clean;
/// - standard output is the message that the pull request lands with.
#[test]
fn the_owner_s_approval_of_the_head_lets_a_held_path_land() {
    let run = assert_judged(
        &[(".github/CODEOWNERS", OWNERS)],
        &[("Maintainer", "APPROVED", Some(HEAD))],
    );

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, MESSAGE);
}

/// The committed file of code owners holds a change to a held path for its
/// owner's approval of the head, and that approval lets it land.
///
/// Scenario: `main`'s tip holds `.github/CODEOWNERS` as this tree commits
/// it, beside the recorded answers of pull request 83 one commit nearer
/// `main`, which hold no review; then, as it was, the one review is
/// `raufer`'s approval of the head.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - with no review, it exits with findings, with exactly the one finding
///   that `@raufer`, whom `.github/CODEOWNERS` names, approved no review of
///   the head `afe4349ab4`, which asks `@raufer` to approve it;
/// - with the approval, it exits clean, and standard output is the message
///   that the pull request lands with.
#[test]
fn the_committed_file_of_code_owners_holds_a_held_path_for_its_owner_s_approval_of_the_head() {
    let owners = [(".github/CODEOWNERS", COMMITTED)];
    let case = assert_edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");

    let unreviewed = run("land --check 83", &owning(answering(&case), &owners));
    let approved = assert_judged(&owners, &[("raufer", "APPROVED", Some(HEAD))]);

    assert_eq!(unreviewed.exit, Exit::Findings);
    assert_eq!(
        unreviewed.out,
        [format!(
            "{CHANGES}, and its code owner `@raufer`, whom `.github/CODEOWNERS` names, approved no review of its head `afe4349ab4`. — fix: Ask `@raufer` to review the head and approve it, then run `cargo xtask land --check 83` again: an approval of an earlier head does not count."
        )]
    );
    assert_eq!(approved.exit, Exit::Clean);
    assert_eq!(approved.out, MESSAGE);
}

/// An approval of an earlier head, by another user, or of no commit does
/// not count, and a review of no commit is said in a note.
///
/// Scenario: the file names `@maintainer`; the one review is
/// `maintainer`'s approval of the commit `0123456789…`; then, as it was,
/// `someone`'s approval of the head; then `maintainer`'s approval that
/// names no commit.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings, with exactly the one finding that the owner
///   approved no review of the head;
/// - the third alone says in a note that the review names no commit and
///   approves no head.
#[test]
fn an_approval_of_an_earlier_head_by_another_user_or_of_no_commit_does_not_count() {
    let owners = [(".github/CODEOWNERS", OWNERS)];
    let earlier = assert_judged(
        &owners,
        &[(
            "maintainer",
            "APPROVED",
            Some("0123456789abcdef0123456789abcdef01234567"),
        )],
    );
    let other = assert_judged(&owners, &[("someone", "APPROVED", Some(HEAD))]);
    let unheaded = assert_judged(&owners, &[("maintainer", "APPROVED", None)]);

    for run in [&earlier, &other, &unheaded] {
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(run.out, [UNAPPROVED]);
    }
    assert_eq!(earlier.err, Vec::<String>::new());
    assert_eq!(
        unheaded.err,
        ["note: a review `APPROVED` by `maintainer` names no commit, so it approves no head."]
    );
}

/// A later request for changes, or a dismissal, takes an approval back, and
/// a later comment does not.
///
/// Scenario: `maintainer` approves the head and then asks for changes; then,
/// as it was, approves it and the approval is dismissed, which GitHub lists
/// as the one review `DISMISSED`; then approves it and then comments.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first two exit with findings, each with exactly the one finding
///   that the owner approved no review of the head;
/// - the third exits clean.
#[test]
fn a_later_request_for_changes_or_a_dismissal_takes_an_approval_back_and_a_comment_does_not() {
    let owners = [(".github/CODEOWNERS", OWNERS)];
    let changes = assert_judged(
        &owners,
        &[
            ("maintainer", "APPROVED", Some(HEAD)),
            ("maintainer", "CHANGES_REQUESTED", Some(HEAD)),
        ],
    );
    let dismissed = assert_judged(&owners, &[("maintainer", "DISMISSED", Some(HEAD))]);
    let commented = assert_judged(
        &owners,
        &[
            ("maintainer", "APPROVED", Some(HEAD)),
            ("maintainer", "COMMENTED", Some(HEAD)),
        ],
    );

    assert_eq!(changes.exit, Exit::Findings);
    assert_eq!(changes.out, [UNAPPROVED]);
    assert_eq!(dismissed.exit, Exit::Findings);
    assert_eq!(dismissed.out, [UNAPPROVED]);
    assert_eq!(commented.exit, Exit::Clean);
}

/// A file of code owners in any other form than one user on every line
/// lets no change to a held path land, and its finding names the line.
///
/// Scenario: `main`'s `.github/CODEOWNERS` is, in turn: a line that names
/// two users; a line that names a team; a line that names an address; a
/// first line that names `@maintainer` and a second that names `@other`; a
/// line that names no owner; and a comment alone. In each, `maintainer`
/// approves the head.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings, with exactly one finding;
/// - each finding names the line that is not in the one form, by its number
///   and its text, and the file of a comment alone says that it names no
///   owner.
#[test]
fn a_file_of_code_owners_in_another_form_lets_no_held_path_land_and_names_the_line() {
    let approval = [("maintainer", "APPROVED", Some(HEAD))];
    let cases = [
        ("* @maintainer @other\n", 1, "* @maintainer @other"),
        ("* @an-org/a-team\n", 1, "* @an-org/a-team"),
        ("* writer@example.org\n", 1, "* writer@example.org"),
        ("* @maintainer\n/docs/ @other\n", 2, "/docs/ @other"),
        ("# owners\n*\n", 2, "*"),
    ];
    let fix = "— fix: Leave it to the maintainer to merge by hand after an independent read: `land` lands a change to a held path once every line of `.github/CODEOWNERS` names the same one user.";

    let empty = assert_judged(&[(".github/CODEOWNERS", "# owners alone\n")], &approval);

    for (text, line, written) in cases {
        let run = assert_judged(&[(".github/CODEOWNERS", text)], &approval);

        assert_eq!(run.exit, Exit::Findings, "{text}");
        assert_eq!(
            run.out,
            [format!(
                "{CHANGES}, and line {line} of `.github/CODEOWNERS` at `main`'s tip, `{written}`, is not in the one form that `land` reads: every line names the same one user, and no team or address. {fix}"
            )],
            "{text}"
        );
    }
    assert_eq!(empty.exit, Exit::Findings);
    assert_eq!(
        empty.out,
        [format!(
            "{CHANGES}, and `.github/CODEOWNERS` at `main`'s tip names no owner, where `land` reads one form alone: every line names the same one user, and no team or address. {fix}"
        )]
    );
}

/// The file of code owners is the first that `main`'s tip holds in the
/// places GitHub reads one, in GitHub's order.
///
/// Scenario: the tip holds `CODEOWNERS` at the top alone, naming
/// `@maintainer`, who approves the head; then both `.github/CODEOWNERS`,
/// naming `@first`, and `CODEOWNERS`, naming `@maintainer`; then
/// `docs/CODEOWNERS` alone, naming `@maintainer`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first and the third exit clean: the file at the top, and the one in
///   `docs/`, are read where no earlier place holds one;
/// - the second exits with findings, with exactly the one finding that
///   `@first`, whom `.github/CODEOWNERS` names, approved no review of the
///   head.
#[test]
fn the_file_of_code_owners_is_the_first_that_the_tip_holds_in_github_s_order() {
    let approval = [("maintainer", "APPROVED", Some(HEAD))];

    let top = assert_judged(&[("CODEOWNERS", "* @maintainer\n")], &approval);
    let both = assert_judged(
        &[
            (".github/CODEOWNERS", "* @first\n"),
            ("CODEOWNERS", "* @maintainer\n"),
        ],
        &approval,
    );
    let docs = assert_judged(&[("docs/CODEOWNERS", "* @maintainer\n")], &approval);

    assert_eq!(top.exit, Exit::Clean);
    assert_eq!(docs.exit, Exit::Clean);
    assert_eq!(both.exit, Exit::Findings);
    assert_eq!(
        both.out,
        [format!(
            "{CHANGES}, and its code owner `@first`, whom `.github/CODEOWNERS` names, approved no review of its head `afe4349ab4`. — fix: Ask `@first` to review the head and approve it, then run `cargo xtask land --check 83` again: an approval of an earlier head does not count."
        )]
    );
}

/// A held file moved out of its place is a change to a held path.
///
/// Scenario: the recorded answers of pull request 83, one commit nearer
/// `main`, with `.claude/hooks/hook.sh` renamed to `tools/hook.sh`, and no
/// file of code owners on `main`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that names
///   `.claude/hooks/hook.sh`, `GOVERNANCE.md` and the missing file of code
///   owners.
#[test]
fn a_held_file_moved_out_of_its_place_is_a_change_to_a_held_path() {
    let case = assert_edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let case = assert_edited(
        &case,
        "{\"filename\":\".claude/hooks/hook.sh\",\"previous_filename\":null}",
        "{\"filename\":\"tools/hook.sh\",\"previous_filename\":\".claude/hooks/hook.sh\"}",
    );

    let run = run("land --check 83", &answering(&case));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, [NO_FILE]);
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
///   files with GitHub's limit, then the held path.
#[test]
fn a_list_of_the_changed_files_cut_short_is_a_finding_beside_the_held_path() {
    let case = assert_edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let case = assert_edited(&case, "\"changed_files\":31", "\"changed_files\":32");

    let run = run("land --check 83", &answering(&case));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: GitHub lists 31 of the 32 changed files of the pull request, and a held path among the rest cannot be seen. — fix: Split the change into pull requests of fewer files: GitHub lists 3,000 files of a pull request at most.",
            NO_FILE,
        ]
    );
}
