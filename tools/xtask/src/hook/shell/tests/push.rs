// SPDX-License-Identifier: MIT OR Apache-2.0
//! A push: to `main`, or forced.

use super::{forced, on, on_topic};
use crate::hook::shell::Refusal;

/// The lines that push to `main`, with the branch `topic` checked out.
pub(super) const TO_MAIN: [&str; 20] = [
    "git push origin main",
    "git push origin HEAD:main",
    "git push origin topic:refs/heads/main",
    "git push origin topic:heads/main",
    "git push -u origin topic main",
    "git push origin --delete main",
    "git push origin :main",
    "git push -- origin main",
    "git push origin 'refs/heads/*:refs/heads/*'",
    "git push origin 'm*'",
    "git push origin 'ma*n'",
    "git push origin 'main*'",
    "git push --all origin",
    "git push --al origin",
    "git push --branches",
    "git push --br",
    "git  push origin main",
    "git send-pack . HEAD:refs/heads/main",
    "git-push origin main",
    "/usr/lib/git-core/git-send-pack origin main",
];

/// The lines that force a push, each with the word that is named.
pub(super) const FORCED: [(&str, &str); 14] = [
    ("git push --force origin topic", "--force"),
    ("git push -f", "-f"),
    ("git push -uf origin topic", "-f"),
    (
        "git push --force-with-lease=topic origin topic",
        "--force-with-lease",
    ),
    ("git push --force-w origin topic", "--force-w"),
    (
        "git push --force-if-includes origin topic",
        "--force-if-includes",
    ),
    ("git push --force-i origin topic", "--force-i"),
    ("git push --mirror", "--mirror"),
    ("git push --mirr origin", "--mirr"),
    ("git push origin +topic", "+topic"),
    ("git push -- origin +topic", "+topic"),
    ("git send-pack --force origin topic", "--force"),
    ("git-push -f origin topic", "-f"),
    ("/usr/lib/git-core/GIT-PUSH --force", "--force"),
];

/// A push whose destination is `main` is refused.
///
/// Scenario: the twenty lines of `TO_MAIN`, with `topic` checked out:
/// `main` named alone, after a colon, as a full name and behind `heads/`,
/// among other branches, to delete, and after `--`; a pattern with `*` that
/// holds `main`, in four forms; every branch asked for by `--all` or
/// `--branches`, whole or cut to a prefix; and `git send-pack` and git's
/// own programs `git-push` and `git-send-pack`, by their names.
///
/// Expected behavior:
/// - each line is refused as a push to `main`.
#[test]
fn a_push_whose_destination_is_main_is_refused() {
    for line in TO_MAIN {
        assert_eq!(on_topic(line), Some(Refusal::PushToMain), "{line}");
    }
}

/// A forced push is refused, and names the word that forces it.
///
/// Scenario: the fourteen lines of `FORCED`: `-f` alone and among other short
/// options, each long option that forces, whole, with a value, or cut to a
/// prefix that git takes, `+` before a branch, also after `--`; and
/// `git send-pack` and git's own program `git-push`, bare, and behind a
/// path in capitals.
///
/// Expected behavior:
/// - each line is refused as a forced push, naming the word as written,
///   without its value.
#[test]
fn a_forced_push_is_refused() {
    for (line, word) in FORCED {
        assert_eq!(on_topic(line), Some(forced(word)), "{line}");
    }
}

/// A push that names no branch writes to the branch checked out.
///
/// Scenario: `git push`, `git push origin`, the same after `-u` and after
/// `--verbose`, `git push -u origin HEAD` and `git push origin @`, on
/// `main`, on `topic`, and where the branch cannot be read; then a push
/// that names `topic`, on `main` and with no branch known.
///
/// Expected behavior:
/// - on `main` each of the six is a push to `main`;
/// - on `topic` each goes ahead;
/// - with no branch known each is refused as naming no branch;
/// - the push that names its branch goes ahead whatever is checked out.
#[test]
fn a_push_that_names_no_branch_writes_to_the_branch_checked_out() {
    for line in [
        "git push",
        "git push origin",
        "git push -u origin",
        "git push --verbose origin",
        "git push -u origin HEAD",
        "git push origin @",
    ] {
        assert_eq!(on(line, Some("main")), Some(Refusal::PushToMain), "{line}");
        assert_eq!(on(line, Some("topic")), None, "{line}");
        assert_eq!(on(line, None), Some(Refusal::PushUnnamed), "{line}");
    }
    assert_eq!(on("git push origin topic", Some("main")), None);
    assert_eq!(on("git push origin topic", None), None);
}

/// A push of tags alone, or of a branch that only resembles `main`, goes
/// ahead with `main` checked out.
///
/// Scenario: with `main` checked out: `--tags` with and without a remote,
/// and cut to `--ta`; a tag named like `main`; `main` pushed to another
/// name; patterns that do not hold `main`; a dry run of another branch; and
/// `--follow-tags` beside a named branch. Then `--t`, which git takes for no
/// option, with nothing named.
///
/// Expected behavior:
/// - each of the first lines goes ahead;
/// - `--t` asks for no tags, so the push writes to `main` and is refused.
#[test]
fn a_push_of_tags_or_of_another_branch_goes_ahead_on_main() {
    for line in [
        "git push origin --tags",
        "git push --tags",
        "git push --ta origin",
        "git push origin refs/tags/main",
        "git push origin main:topic",
        "git push origin 'feature/*'",
        "git push origin 'mainx*'",
        "git push origin '*x'",
        "git push origin 'refs/heads/x*:refs/heads/x*'",
        "git push origin 'mai*in'",
        "git push origin 'topic/main*'",
        "git push -n origin topic",
        "git push --follow-tags origin topic",
        "git push -u origin feature/main-menu",
    ] {
        assert_eq!(on(line, Some("main")), None, "{line}");
    }
    assert_eq!(on("git push --t", Some("main")), Some(Refusal::PushToMain));
}

/// The value of an option of `git push` is no branch.
///
/// Scenario: with `topic` checked out, `git push origin`, then each of the
/// four long options that take a value, `--rep`, a prefix of one, and `-o`
/// alone and after `-u`, each with `main` as that value, then `topic`.
///
/// Expected behavior:
/// - each line goes ahead, since `main` is the option's value and no
///   branch.
#[test]
fn the_value_of_an_option_of_push_is_no_branch() {
    for option in [
        "--push-option",
        "--repo",
        "--receive-pack",
        "--exec",
        "--rep",
        "-o",
        "-uo",
    ] {
        assert_eq!(
            on_topic(&format!("git push origin {option} main topic")),
            None,
            "{option}"
        );
    }
}
