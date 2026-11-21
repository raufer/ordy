// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seventh reason: a pull request that changes a held path lands only
//! with an approving review by a code owner of that head.
//!
//! The held paths are [`paths`], the one function that every reader of them
//! calls. A changed file is read by its name and, when it was renamed, by
//! its name before, so that a held file moved out is held too.
//!
//! The code owners are read from `.github/CODEOWNERS` at `main`'s tip, the
//! file that GitHub reads for a pull request into `main`; where the tip
//! holds none, a change to a held path does not land. No endpoint of
//! GitHub says who owns a path, and the file's patterns are a format of
//! their own, so the file is read as a whole: a code owner is each user
//! that any of its lines names, `@login`, and a team (`@org/team`) or an
//! address names no one that `land` can tell. With one owner for every
//! path, as the file is meant to begin, this is GitHub's own reading.
//!
//! A code owner approved the head when that owner's latest review that
//! approves, asks for changes or was dismissed approves, and names the
//! head: an approval of an earlier head does not count. Logins are compared
//! as GitHub compares them, without case.

use crate::finding::Finding;
use crate::stages::quoted;

use super::answers::{Answers, Review};
use super::github::CODEOWNERS;
use super::judge::{held_by, short};

/// The paths whose change waits for a code owner, each a file or, ending
/// in `/`, a folder: what `GOVERNANCE.md` names as the files that judge a
/// change, less `tools/xtask/`, which it lets merge as any other change
/// until the tool is complete, and with the root `Cargo.toml` whole, since
/// its `[workspace.lints]` is held and a path cannot tell a table.
const HELD: [&str; 11] = [
    ".github/workflows/",
    ".claude/hooks/",
    ".claude/settings.json",
    "crates/map.toml",
    "deny.toml",
    "clippy.toml",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "Cargo.toml",
    "perch.yaml",
    ".perch/rules/",
];

/// The states of a review that decide whether its author approves.
const DECIDING: [&str; 3] = ["APPROVED", "CHANGES_REQUESTED", "DISMISSED"];

/// The state of a review that approves.
const APPROVED: &str = "APPROVED";

/// Returns the held paths.
#[must_use]
pub const fn paths() -> &'static [&'static str] {
    &HELD
}

/// Returns whether a change to `path` waits for a code owner.
#[must_use]
pub fn holds(path: &str) -> bool {
    paths()
        .iter()
        .any(|held| path == *held || (held.ends_with('/') && path.starts_with(held)))
}

/// Returns each user that the text of `.github/CODEOWNERS` names, by login,
/// sorted and once, as the file first spells it: every word after a line's
/// pattern that opens with `@` and holds no `/`, up to a word that opens a
/// comment.
#[must_use]
pub fn owners(text: &str) -> Vec<String> {
    let mut logins: Vec<String> = text
        .lines()
        .flat_map(|line| {
            line.split_whitespace()
                .take_while(|word| !word.starts_with('#'))
                .skip(1)
        })
        .filter_map(|word| word.strip_prefix('@'))
        .filter(|login| !login.is_empty() && !login.contains('/'))
        .map(str::to_owned)
        .collect();
    // A stable sort, so that of two spellings of one login the file's first
    // is kept.
    logins.sort_by_key(|login| login.to_lowercase());
    logins.dedup_by(|one, other| one.eq_ignore_ascii_case(other));
    logins
}

/// Returns whether `login` approved `head`, from `reviews` in GitHub's
/// order.
#[must_use]
pub fn approved(reviews: &[Review], login: &str, head: &str) -> bool {
    reviews
        .iter()
        .rev()
        .find(|review| {
            review.login.eq_ignore_ascii_case(login) && DECIDING.contains(&review.state.as_str())
        })
        .is_some_and(|review| review.state == APPROVED && review.commit == head)
}

/// Returns the seventh reason's findings: a list of the changed files that
/// GitHub gives cut short, and a held path that changes with no code
/// owner's approval of the head.
#[must_use]
pub fn findings(answers: &Answers) -> Vec<Finding> {
    let number = answers.number;
    let mut found = Vec::new();
    let listed = answers.files.len();
    let counted = answers.pull.files;
    let whole = u64::try_from(listed).is_ok_and(|listed| listed >= counted);
    if !whole {
        found.push(held_by(
            number,
            &format!(
                "GitHub lists {listed} of the {counted} changed files of the pull request, and a held path among the rest cannot be seen."
            ),
            "Split the change into pull requests of fewer files: GitHub lists 3,000 files of a pull request at most.",
        ));
    }
    let mut touched: Vec<&str> = answers
        .files
        .iter()
        .flat_map(|file| std::iter::once(file.path.as_str()).chain(file.before.as_deref()))
        .filter(|path| holds(path))
        .collect();
    touched.sort_unstable();
    touched.dedup();
    if touched.is_empty() {
        return found;
    }
    let changes = format!(
        "The pull request changes the held path(s) {}",
        quoted(&touched)
    );
    let Some(text) = &answers.owners else {
        found.push(held_by(
            number,
            &format!(
                "{changes}, and `main`'s tip holds no `{CODEOWNERS}` yet, so no code owner can approve it."
            ),
            &format!(
                "Leave it to the maintainer to merge: `land` lands a change to a held path once `{CODEOWNERS}` is on `main` and a code owner approves the head."
            ),
        ));
        return found;
    };
    let logins = owners(text);
    let head = &answers.pull.head;
    if logins
        .iter()
        .any(|login| approved(&answers.reviews, login, head))
    {
        return found;
    }
    let named = if logins.is_empty() {
        "names no user".to_owned()
    } else {
        let at: Vec<String> = logins.iter().map(|login| format!("@{login}")).collect();
        format!("names {}", quoted(&at))
    };
    found.push(held_by(
        number,
        &format!(
            "{changes}, and no code owner approved its head `{}`: `{CODEOWNERS}` {named}.",
            short(head)
        ),
        &format!(
            "Ask a code owner to review the head and approve it, then run `cargo xtask land --check {number}` again: an approval of an earlier head does not count."
        ),
    ));
    found
}
