// SPDX-License-Identifier: MIT OR Apache-2.0
//! Who may open a pull request that lands, and who may stop one: the
//! project's bot, and the code owner, the one user that `main`'s file of
//! code owners names.
//!
//! The code owner is read from the file of code owners at `main`'s tip, in
//! the first of the places that GitHub reads one
//! ([`super::checkout::OWNERS`]), in one form alone: every line names the
//! same one user, `@login`, and no team or address. No endpoint of GitHub
//! says who owns a path, and the file's patterns are not read: with one
//! owner for every line they need not be. A file of any other form, and no
//! file, hold every pull request, since neither who opened it as one who
//! may nor who may stop it can then be read.
//!
//! The first reason holds a pull request that neither the bot nor the code
//! owner opened: the maintainer reads it and merges it. The bot is told by
//! its account's id ([`BOT_ID`]) and by no login: GitHub keeps an account's
//! id through a change of its login, and gives a login that an account lets
//! go to whoever takes it next. The sixth holds one
//! whose code owner's latest review that decides asks for changes, at any
//! head, as GitHub's own reading of reviews for a merge has it: a review
//! decides when it approves or asks for changes. A comment decides nothing,
//! since GitHub lists every reply in a thread as a review `COMMENTED`; nor
//! does a review that was dismissed, which GitHub lists as `DISMISSED`. So
//! a later approval lifts the stop, and so does the request's dismissal,
//! while the dismissal of a later approval leaves an earlier request
//! standing. Who dismissed a review is not read: GitHub lists a dismissed
//! review under its author, and the stop is the code owner's to lift. Logins
//! are compared as GitHub compares them, without case.

use crate::finding::Finding;

use super::answers::{Answers, Owners, Review};
use super::judge::held_by;

/// The id of the account of the project's bot, as GitHub's REST API gives
/// it in a pull request's `user.id`.
pub const BOT_ID: u64 = 359_646_967;

/// The states of a review that decide whether its author stops a change.
const DECIDING: [&str; 2] = ["APPROVED", "CHANGES_REQUESTED"];

/// The state of a review that asks for changes.
const CHANGES: &str = "CHANGES_REQUESTED";

/// What a fix says when the code owner cannot be read.
const UNREAD: &str = "Leave it to the maintainer to merge by hand after an independent read, and put on `main` a file of code owners whose every line names the same one user, and no team or address.";

/// Returns the one user that the text of a file of code owners names, by
/// login, as its first line spells it.
///
/// # Errors
///
/// Returns the line that is not in the one form, by its number and its
/// text: a line that names no owner, more than one, a team, an address or
/// another user than the first; line 1 and no text for a file that names
/// no owner.
pub fn owner(text: &str) -> Result<String, (u32, String)> {
    let mut found: Option<String> = None;
    for (index, line) in text.lines().enumerate() {
        let words: Vec<&str> = line
            .split_whitespace()
            .take_while(|word| !word.starts_with('#'))
            .collect();
        if words.is_empty() {
            continue;
        }
        let number = u32::try_from(index + 1).unwrap_or(u32::MAX);
        let out_of_form = || (number, line.trim().to_owned());
        let [_, named] = words.as_slice() else {
            return Err(out_of_form());
        };
        let Some(login) = named
            .strip_prefix('@')
            .filter(|login| !login.is_empty() && !login.contains('/'))
        else {
            return Err(out_of_form());
        };
        match &found {
            Some(first) if !first.eq_ignore_ascii_case(login) => return Err(out_of_form()),
            Some(_) => {}
            None => found = Some(login.to_owned()),
        }
    }
    found.ok_or((1, String::new()))
}

/// Returns whether the latest review of `login` that decides, of `reviews`
/// in GitHub's order, asks for changes.
#[must_use]
pub fn stops(reviews: &[Review], login: &str) -> bool {
    reviews
        .iter()
        .rev()
        .find(|review| {
            review.login.eq_ignore_ascii_case(login) && DECIDING.contains(&review.state.as_str())
        })
        .is_some_and(|review| review.state == CHANGES)
}

/// Returns the code owner's login, or why it cannot be read, as the end of
/// a sentence.
fn read(answers: &Answers) -> Result<String, String> {
    let Some(Owners { path, text }) = &answers.owners else {
        return Err("`main`'s tip holds no file of code owners".to_owned());
    };
    owner(text).map_err(|(line, written)| {
        if written.is_empty() {
            format!("`{path}` at `main`'s tip names no owner, where `land` reads one form alone")
        } else {
            format!(
                "line {line} of `{path}` at `main`'s tip, `{written}`, is not in the one form that `land` reads: every line names the same one user, and no team or address"
            )
        }
    })
}

/// Returns the first reason's finding of who opened the pull request: one
/// who is neither the project's bot nor the code owner, or one who is not
/// the bot where the code owner cannot be read.
#[must_use]
pub fn authored(answers: &Answers) -> Vec<Finding> {
    if answers.pull.author_id == Some(BOT_ID) {
        return Vec::new();
    }
    let author = &answers.pull.author;
    let number = answers.number;
    let by = if author.is_empty() {
        "an account that is gone".to_owned()
    } else if let Some(id) = answers.pull.author_id {
        format!("`{author}`, the account `{id}`")
    } else {
        format!("`{author}`")
    };
    match read(answers) {
        Ok(login) if login.eq_ignore_ascii_case(author) => Vec::new(),
        Ok(login) => vec![held_by(
            number,
            &format!(
                "The pull request was opened by {by}, who is neither the project's bot, the account `{BOT_ID}`, nor the code owner `@{login}`."
            ),
            "Leave it to the maintainer, who reads it and merges it, as `GOVERNANCE.md` says: `land` lands a pull request that the project's bot or the code owner opened.",
        )],
        Err(why) => vec![held_by(
            number,
            &format!(
                "The pull request was opened by {by}, who is not the project's bot, the account `{BOT_ID}`, and the code owner cannot be read: {why}."
            ),
            UNREAD,
        )],
    }
}

/// Returns the sixth reason's finding of a stop: the code owner's latest
/// review that decides asks for changes, or the code owner cannot be read.
#[must_use]
pub fn stop(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    match read(answers) {
        Ok(login) if stops(&answers.reviews, &login) => vec![held_by(
            number,
            &format!(
                "The latest review of the code owner `@{login}` that approves or asks for changes asks for changes, and a request for changes stops the pull request at any head."
            ),
            &format!(
                "Answer what `@{login}` asked: the stop is `@{login}`'s to lift, by approving the pull request or by dismissing the request, and an agent never dismisses a review; then run `cargo xtask land --check {number}` again: a comment does not lift it."
            ),
        )],
        Ok(_) => Vec::new(),
        Err(why) => vec![held_by(
            number,
            &format!(
                "The code owner cannot be read: {why}, so a request for changes, which stops a pull request, cannot be seen."
            ),
            UNREAD,
        )],
    }
}
