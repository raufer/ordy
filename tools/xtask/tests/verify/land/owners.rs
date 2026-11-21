// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason, on the recorded answers of pull request 83 made by
//! hand one commit nearer `main`, so that its held path,
//! `.claude/hooks/hook.sh`, is all that holds it: who may approve it, and
//! which approval counts.

use xtask::finding::Exit;

use super::{HEAD, MESSAGE, OPEN_BEHIND, answering, edited};
use crate::fake::{Run, run, tool_lines};

/// What GitHub answers for a commit that holds no `.github/CODEOWNERS`.
const NO_OWNERS: &str = "{\"data\":{\"repository\":{\"object\":null}}}";

/// The line that names the reviews' fields, and the empty answer after it.
const NO_REVIEWS: &str = "--jq .[]|{login:.user.login,state,commit_id}\n\n";

/// The finding of a held path that no code owner approved, where the file
/// names the one user `@maintainer`.
const UNAPPROVED: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh`, and no code owner approved its head `afe4349ab4`: `.github/CODEOWNERS` names `@maintainer`. — fix: Ask a code owner to review the head and approve it, then run `cargo xtask land --check 83` again: an approval of an earlier head does not count.";

/// The finding of a held path where `main` holds no file of code owners.
const NO_FILE: &str = "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh`, and `main`'s tip holds no `.github/CODEOWNERS` yet, so no code owner can approve it. — fix: Leave it to the maintainer to merge: `land` lands a change to a held path once `.github/CODEOWNERS` is on `main` and a code owner approves the head.";

/// Runs `land --check 83` with the file of code owners `owners`, as its
/// JSON string, and the reviews `reviews`, each as `(login, state,
/// commit)`.
fn judged(owners: &str, reviews: &[(&str, &str, &str)]) -> Run {
    let case = edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let case = edited(
        &case,
        NO_OWNERS,
        &format!(
            "{{\"data\":{{\"repository\":{{\"object\":{{\"isTruncated\":false,\"text\":\"{owners}\"}}}}}}}}"
        ),
    );
    let lines: Vec<String> = reviews
        .iter()
        .map(|(login, state, commit)| {
            format!("{{\"commit_id\":\"{commit}\",\"login\":\"{login}\",\"state\":\"{state}\"}}\n")
        })
        .collect();
    let case = edited(
        &case,
        NO_REVIEWS,
        &format!(
            "--jq .[]|{{login:.user.login,state,commit_id}}\n{}",
            lines.concat()
        ),
    );
    run("land --check 83", &answering(&case))
}

/// The file of code owners that names one user among a comment and a team.
const OWNERS: &str = "# Who approves a held path.\\n* @maintainer @an-org/a-team # every path\\n";

/// A code owner's approval of the head lets a change to a held path land,
/// whatever the case of the login.
///
/// Scenario: `main`'s file of code owners names `@maintainer`, beside a
/// comment and a team, and the one review is `Maintainer`'s approval of the
/// head.
///
/// Expected behavior:
/// - it exits clean;
/// - standard output is the message that the pull request lands with.
#[test]
fn a_code_owner_s_approval_of_the_head_lets_a_held_path_land() {
    let run = judged(OWNERS, &[("Maintainer", "APPROVED", HEAD)]);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, MESSAGE);
}

/// An approval of an earlier head, or by a user that the file does not
/// name, does not count.
///
/// Scenario: the file names `@maintainer`; the one review is
/// `maintainer`'s approval of the commit `0123456789…`; then, as it was,
/// `someone`'s approval of the head.
///
/// Expected behavior:
/// - each exits with findings, with exactly the one finding that no code
///   owner approved the head, naming `@maintainer`.
#[test]
fn an_approval_of_an_earlier_head_or_by_another_user_does_not_count() {
    let earlier = judged(
        OWNERS,
        &[(
            "maintainer",
            "APPROVED",
            "0123456789abcdef0123456789abcdef01234567",
        )],
    );
    let other = judged(OWNERS, &[("someone", "APPROVED", HEAD)]);

    assert_eq!(earlier.exit, Exit::Findings);
    assert_eq!(earlier.out, [UNAPPROVED]);
    assert_eq!(other.exit, Exit::Findings);
    assert_eq!(other.out, [UNAPPROVED]);
}

/// A later request for changes, or a dismissal, takes an approval back, and
/// a later comment does not.
///
/// Scenario: `maintainer` approves the head and then asks for changes; then,
/// as it was, approves it and the approval is dismissed, which GitHub lists
/// as the one review `DISMISSED`; then approves it and then comments.
///
/// Expected behavior:
/// - the first two exit with findings, each with exactly the one finding
///   that no code owner approved the head;
/// - the third exits clean.
#[test]
fn a_later_request_for_changes_or_a_dismissal_takes_an_approval_back_and_a_comment_does_not() {
    let changes = judged(
        OWNERS,
        &[
            ("maintainer", "APPROVED", HEAD),
            ("maintainer", "CHANGES_REQUESTED", HEAD),
        ],
    );
    let dismissed = judged(OWNERS, &[("maintainer", "DISMISSED", HEAD)]);
    let commented = judged(
        OWNERS,
        &[
            ("maintainer", "APPROVED", HEAD),
            ("maintainer", "COMMENTED", HEAD),
        ],
    );

    assert_eq!(changes.exit, Exit::Findings);
    assert_eq!(changes.out, [UNAPPROVED]);
    assert_eq!(dismissed.exit, Exit::Findings);
    assert_eq!(dismissed.out, [UNAPPROVED]);
    assert_eq!(commented.exit, Exit::Clean);
}

/// A file of code owners that names no user lets no change to a held path
/// land.
///
/// Scenario: the file names a team and an address and no user, and the
/// team approves the head.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly the one finding that no code owner
///   approved the head, saying that the file names no user.
#[test]
fn a_file_of_code_owners_that_names_no_user_lets_no_held_path_land() {
    let run = judged(
        "* @an-org/a-team writer@example.org\\n",
        &[("an-org/a-team", "APPROVED", HEAD)],
    );

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The pull request changes the held path(s) `.claude/hooks/hook.sh`, and no code owner approved its head `afe4349ab4`: `.github/CODEOWNERS` names no user. — fix: Ask a code owner to review the head and approve it, then run `cargo xtask land --check 83` again: an approval of an earlier head does not count."
        ]
    );
}

/// A held file moved out of its place is a change to a held path.
///
/// Scenario: the recorded answers of pull request 83, one commit nearer
/// `main`, with `.claude/hooks/hook.sh` renamed to `tools/hook.sh`, and no
/// file of code owners on `main`.
///
/// Expected behavior:
/// - it exits with findings;
/// - standard output holds exactly the one finding that names
///   `.claude/hooks/hook.sh` and the missing file of code owners.
#[test]
fn a_held_file_moved_out_of_its_place_is_a_change_to_a_held_path() {
    let case = edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let case = edited(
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
/// - it exits with findings;
/// - standard output holds exactly two findings: the 31 listed of the 32
///   files with GitHub's limit, then the held path.
#[test]
fn a_list_of_the_changed_files_cut_short_is_a_finding_beside_the_held_path() {
    let case = edited(OPEN_BEHIND, "\"behindBy\":1", "\"behindBy\":0");
    let case = edited(&case, "\"changed_files\":31", "\"changed_files\":32");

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

/// A file of code owners that GitHub gives cut short is a failure of `gh`,
/// and no verdict.
///
/// Scenario: GitHub answers for `main`'s file of code owners that its text
/// is cut short.
///
/// Expected behavior:
/// - it exits with a failed tool, and prints no finding;
/// - standard error holds exactly one line of a failed tool, which says
///   that the answer for the code owners is not what `land` reads, since it
///   gives the file cut short.
#[test]
fn a_file_of_code_owners_given_cut_short_is_a_failure_of_gh() {
    let case = edited(
        OPEN_BEHIND,
        NO_OWNERS,
        "{\"data\":{\"repository\":{\"object\":{\"isTruncated\":true,\"text\":\"* @maintainer\"}}}}",
    );

    let run = run("land --check 83", &answering(&case));

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `gh` failed: GitHub's answer for the code owners at `main`'s tip is not what `land` reads. It gives the file cut short. — fix: Run `gh --version`, and use a `gh` that answers in GitHub's own JSON; then run `cargo xtask land --check` again."
        ]
    );
}
