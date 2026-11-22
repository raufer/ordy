// SPDX-License-Identifier: MIT OR Apache-2.0
//! Who may open a pull request that lands, and who may stop one, on the
//! recorded answers of pull request 83 made by hand into one that may land
//! ([`super::assert_may_land`]): the author, against the project's bot and
//! the code owner; the code owner's latest review; and the file of code
//! owners that names that owner, in its form and its place.

use xtask::finding::Exit;

use super::{CODEOWNERS, MESSAGE, answering, assert_edited, assert_may_land, owning};
use crate::fake::{Run, run};

/// The line that names the reviews' fields, and the empty answer after it.
const NO_REVIEWS: &str = "--jq .[]|{login:.user.login,state}\n\n";

/// The finding of a stop by the code owner `@raufer`.
const STOP: &str = "[land] pull/83:1: The latest review of the code owner `@raufer` that approves or asks for changes asks for changes, and a request for changes stops the pull request at any head. — fix: Answer what `@raufer` asked: the stop is `@raufer`'s to lift, by approving the pull request or by dismissing the request, and an agent never dismisses a review; then run `cargo xtask land --check 83` again: a comment does not lift it.";

/// What a fix says when the code owner cannot be read.
const UNREAD: &str = "Leave it to the maintainer to merge by hand after an independent read, and put on `main` a file of code owners whose every line names the same one user, and no team or address.";

/// Runs `land --check 83` over the pull request that may land, opened by
/// `author` (JSON: a quoted login, or `null`), whose reviews are `reviews`,
/// each as `(login, state)`, and whose tip holds the file of code owners of
/// `owners`, as `(path, text)`; holds that each text changed stands once.
fn assert_judged(author: &str, reviews: &[(&str, &str)], owners: &[(&str, &str)]) -> Run {
    let case = assert_edited(
        &assert_may_land(),
        "{\"author\":\"raufer\",",
        &format!("{{\"author\":{author},"),
    );
    let lines: Vec<String> = reviews
        .iter()
        .map(|(login, state)| format!("{{\"login\":\"{login}\",\"state\":\"{state}\"}}\n"))
        .collect();
    let case = assert_edited(
        &case,
        NO_REVIEWS,
        &format!("--jq .[]|{{login:.user.login,state}}\n{}", lines.concat()),
    );
    run("land --check 83", &owning(answering(&case), owners))
}

/// Returns the finding of a pull request opened by `by`, who is neither the
/// bot nor the code owner `@raufer`.
fn opened_by(by: &str) -> String {
    format!(
        "[land] pull/83:1: The pull request was opened by {by}, who is neither the project's bot `ordy-bot[bot]` nor the code owner `@raufer`. — fix: Leave it to the maintainer, who reads it and merges it, as `GOVERNANCE.md` says: `land` lands a pull request that the project's bot or the code owner opened."
    )
}

/// A request for changes by the code owner stops a change at any head
/// until an approval of theirs or the request's dismissal lifts it, and a
/// comment lifts nothing.
///
/// Scenario: the pull request that may land, which touches no held path,
/// opened by `raufer`, whom the committed `.github/CODEOWNERS` names; its
/// reviews are, in turn: `raufer` approves and then asks for changes;
/// `Raufer` asks for changes and then `raufer` comments, as a reply in a
/// thread is listed; asks for changes and then leaves a pending review;
/// asks for changes and then approves, the approval later dismissed, which
/// GitHub lists as a review `DISMISSED`; asks for changes and then
/// approves; the request dismissed, the one review `DISMISSED`; and
/// `someone` asks for changes.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first four exit with findings, each with exactly the one finding
///   that the code owner's latest review asks for changes;
/// - the other three exit clean, with the message that the pull request
///   lands with.
#[test]
fn a_request_for_changes_by_the_code_owner_stops_a_change_until_an_approval_or_its_dismissal() {
    let owners = [(".github/CODEOWNERS", CODEOWNERS)];
    let author = "\"raufer\"";
    let asked = ("raufer", "CHANGES_REQUESTED");
    let stopped = [
        assert_judged(author, &[("raufer", "APPROVED"), asked], &owners),
        assert_judged(
            author,
            &[("Raufer", "CHANGES_REQUESTED"), ("raufer", "COMMENTED")],
            &owners,
        ),
        assert_judged(author, &[asked, ("raufer", "PENDING")], &owners),
        assert_judged(author, &[asked, ("raufer", "DISMISSED")], &owners),
    ];
    let lifted = [
        assert_judged(author, &[asked, ("raufer", "APPROVED")], &owners),
        assert_judged(author, &[("raufer", "DISMISSED")], &owners),
        assert_judged(author, &[("someone", "CHANGES_REQUESTED")], &owners),
    ];

    for run in &stopped {
        assert_eq!(run.exit, Exit::Findings);
        assert_eq!(run.out, [STOP]);
    }
    for run in &lifted {
        assert_eq!(run.exit, Exit::Clean);
        assert_eq!(run.out, MESSAGE);
    }
}

/// A pull request lands only when the project's bot or the code owner
/// opened it.
///
/// Scenario: the pull request that may land, with no review, opened in turn
/// by `ordy-bot[bot]`, by `importa-bot[bot]`, the login that the bot
/// carries until its App is renamed, by `Raufer`, by `someone`, and by an
/// account that is gone, which GitHub answers as `null`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first three exit clean, with the message that the pull request
///   lands with: either login of the bot is the bot's, and the code owner's
///   login is compared without case;
/// - the other two exit with findings, each with exactly the one finding
///   that names who opened it and leaves it to the maintainer.
#[test]
fn a_pull_request_lands_only_when_the_bot_or_the_code_owner_opened_it() {
    let owners = [(".github/CODEOWNERS", CODEOWNERS)];

    let bot = assert_judged("\"ordy-bot[bot]\"", &[], &owners);
    let former = assert_judged("\"importa-bot[bot]\"", &[], &owners);
    let owner = assert_judged("\"Raufer\"", &[], &owners);
    let someone = assert_judged("\"someone\"", &[], &owners);
    let gone = assert_judged("null", &[], &owners);

    for run in [&bot, &former, &owner] {
        assert_eq!(run.exit, Exit::Clean);
        assert_eq!(run.out, MESSAGE);
    }
    assert_eq!(someone.exit, Exit::Findings);
    assert_eq!(someone.out, [opened_by("`someone`")]);
    assert_eq!(gone.exit, Exit::Findings);
    assert_eq!(gone.out, [opened_by("an account that is gone")]);
}

/// A file of code owners that cannot be read holds every change, as an
/// author that is not the bot and as a stop that cannot be seen.
///
/// Scenario: the pull request that may land, with no review: opened by
/// `raufer`, with no file of code owners at `main`'s tip; then opened by
/// `ordy-bot[bot]`, with none; then opened by `ordy-bot[bot]`, with
/// a `.github/CODEOWNERS` whose one line names two users.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings;
/// - the first holds exactly two findings: that `raufer` is not the bot
///   and the code owner cannot be read, then that a stop cannot be seen;
/// - the second holds exactly the one finding that a stop cannot be seen;
/// - the third holds exactly the one finding that a stop cannot be seen,
///   which names the line that is out of form.
#[test]
fn a_file_of_code_owners_that_cannot_be_read_holds_every_change() {
    let none = "`main`'s tip holds no file of code owners";
    let unseen = |why: &str| {
        format!(
            "[land] pull/83:1: The code owner cannot be read: {why}, so a request for changes, which stops a pull request, cannot be seen. — fix: {UNREAD}"
        )
    };

    let by_owner = assert_judged("\"raufer\"", &[], &[]);
    let by_bot = assert_judged("\"ordy-bot[bot]\"", &[], &[]);
    let two = assert_judged(
        "\"ordy-bot[bot]\"",
        &[],
        &[(".github/CODEOWNERS", "* @raufer @other\n")],
    );

    for run in [&by_owner, &by_bot, &two] {
        assert_eq!(run.exit, Exit::Findings);
    }
    assert_eq!(
        by_owner.out,
        [
            format!(
                "[land] pull/83:1: The pull request was opened by `raufer`, who is not the project's bot `ordy-bot[bot]`, and the code owner cannot be read: {none}. — fix: {UNREAD}"
            ),
            unseen(none),
        ]
    );
    assert_eq!(by_bot.out, [unseen(none)]);
    assert_eq!(
        two.out,
        [unseen(
            "line 1 of `.github/CODEOWNERS` at `main`'s tip, `* @raufer @other`, is not in the one form that `land` reads: every line names the same one user, and no team or address"
        )]
    );
}

/// The code owner is read from the first file of code owners that `main`'s
/// tip holds, in the order in which GitHub reads one.
///
/// Scenario: the pull request that may land, opened by `raufer`, with no
/// review; the tip holds `CODEOWNERS` at the top alone, naming `@raufer`;
/// then both `.github/CODEOWNERS`, naming `@first`, and `CODEOWNERS`,
/// naming `@raufer`; then `docs/CODEOWNERS` alone, naming `@raufer`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - the first and the third exit clean: the file at the top, and the one in
///   `docs/`, are read where no earlier place holds one;
/// - the second exits with findings, with exactly the one finding that
///   `raufer` is neither the bot nor the code owner `@first`.
#[test]
fn the_code_owner_is_read_from_the_first_file_that_the_tip_holds_in_github_s_order() {
    let author = "\"raufer\"";

    let top = assert_judged(author, &[], &[("CODEOWNERS", "* @raufer\n")]);
    let both = assert_judged(
        author,
        &[],
        &[
            (".github/CODEOWNERS", "* @first\n"),
            ("CODEOWNERS", "* @raufer\n"),
        ],
    );
    let docs = assert_judged(author, &[], &[("docs/CODEOWNERS", "* @raufer\n")]);

    assert_eq!(top.exit, Exit::Clean);
    assert_eq!(docs.exit, Exit::Clean);
    assert_eq!(both.exit, Exit::Findings);
    assert_eq!(
        both.out,
        [
            "[land] pull/83:1: The pull request was opened by `raufer`, who is neither the project's bot `ordy-bot[bot]` nor the code owner `@first`. — fix: Leave it to the maintainer, who reads it and merges it, as `GOVERNANCE.md` says: `land` lands a pull request that the project's bot or the code owner opened."
        ]
    );
}
