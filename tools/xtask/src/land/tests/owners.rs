// SPDX-License-Identifier: MIT OR Apache-2.0
//! The code owner, read from a file of code owners, and the stop that the
//! code owner's latest review puts on a change.

use crate::land::answers::Review;
use crate::land::owners::{owner, stops};

/// The code owner is the one user that every line of the file names, as
/// its first line spells it.
///
/// Scenario: a file of a comment, a line that names `@maintainer` with a
/// comment of its own after it, a blank line and a line that names
/// `@Maintainer`; then six files that each break the form in one place, and
/// three that name no owner.
///
/// Expected behavior:
/// - the first file's owner is `maintainer`, as its first line spells it;
/// - a line of two users, of a team, of an address, of no owner, of an
///   owner with no name, and a later line of another user are each the
///   line that is out of form, by its number and its text;
/// - a file of comments alone, an empty one, and one of blank lines alone
///   name no owner: line 1 with no text.
#[test]
fn the_code_owner_is_the_one_user_that_every_line_of_a_file_names() {
    let text = "# Who approves.\n* @maintainer # every path\n\n/docs/ @Maintainer\n";

    assert_eq!(owner(text), Ok("maintainer".to_owned()));
    for (text, line, written) in [
        ("* @maintainer @other\n", 1, "* @maintainer @other"),
        ("* @an-org/a-team\n", 1, "* @an-org/a-team"),
        ("* writer@example.org\n", 1, "* writer@example.org"),
        ("# owners\n*\n", 2, "*"),
        ("* @\n", 1, "* @"),
        (
            "* @maintainer\n/docs/ @other # not the same\n",
            2,
            "/docs/ @other # not the same",
        ),
    ] {
        assert_eq!(owner(text), Err((line, written.to_owned())), "{text}");
    }
    for text in ["# owners alone\n", "", "\n\n"] {
        assert_eq!(owner(text), Err((1, String::new())), "{text:?}");
    }
}

/// A code owner stops a change when their latest review that approves or
/// asks for changes asks for changes: a later approval or the request's
/// dismissal lifts it, and a comment does not.
///
/// Scenario: the reviews of `maintainer` are asked about in twelve
/// sequences, each given as GitHub lists them, the oldest first.
///
/// Expected behavior:
/// - a request for changes, an approval then a request, a request then a
///   pending review, a request in another case of the login, a comment then
///   a request, a request then a comment, and a request then a dismissed
///   approval each stop the change;
/// - no review, an approval, a request then an approval, a dismissed
///   request, and another user's request each leave it unstopped.
#[test]
fn a_code_owner_stops_a_change_when_their_latest_review_that_decides_asks_for_changes() {
    let review = |login: &str, state: &str| Review {
        login: login.to_owned(),
        state: state.to_owned(),
    };
    let asked = review("maintainer", "CHANGES_REQUESTED");
    let stopped = [
        vec![asked.clone()],
        vec![review("maintainer", "APPROVED"), asked.clone()],
        vec![asked.clone(), review("maintainer", "PENDING")],
        vec![review("Maintainer", "CHANGES_REQUESTED")],
        vec![review("maintainer", "COMMENTED"), asked.clone()],
        vec![asked.clone(), review("maintainer", "COMMENTED")],
        vec![asked.clone(), review("maintainer", "DISMISSED")],
    ];
    let unstopped = [
        vec![],
        vec![review("maintainer", "APPROVED")],
        vec![asked.clone(), review("maintainer", "APPROVED")],
        vec![review("maintainer", "DISMISSED")],
        vec![review("someone", "CHANGES_REQUESTED")],
    ];

    for reviews in &stopped {
        assert!(stops(reviews, "maintainer"), "{reviews:?}");
    }
    for reviews in &unstopped {
        assert!(!stops(reviews, "maintainer"), "{reviews:?}");
    }
}
