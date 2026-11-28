// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh`'s own commands: a merge and an approving review made by hand, a
//! call that the guard cannot read, and where the words of a command stand
//! among its options.

use super::on_topic;
use crate::hook::shell::Refusal;

/// The lines of `gh pr merge` that are refused as a merge.
pub(super) const MERGED: [&str; 27] = [
    "gh pr merge",
    "gh pr merge 41",
    "gh pr merge 41 --squash",
    "gh pr merge --auto --squash 41",
    "gh pr merge 41 --admin --rebase",
    "gh pr merge https://github.com/o/r/pull/41 -m",
    "gh pr merge topic -sd",
    "gh pr merge 41 --merge --match-head-commit 0123abc",
    "gh pr merge 41 -s -t 'a subject' -b 'a body'",
    "gh pr -R o/r merge 41 -s",
    "gh pr --repo o/r merge 41",
    "gh -R o/r pr merge 41",
    "gh --squash 41 pr merge",
    "gh --repo pr pr merge 41",
    "gh --admin pr merge 41",
    "gh pr '' merge",
    "gh '' pr \"\" merge 41 --squash",
    "GH_REPO=o/r gh pr merge 41",
    "/opt/homebrew/bin/gh pr merge 41",
    "GH pr merge 41",
    "env GH_HOST=github.com gh pr merge 41",
    "timeout 60 gh pr merge 41 --squash",
    "bash -c 'gh pr merge 41 --squash'",
    "git fetch origin; gh pr merge 41",
    "gh pr merge 41 --disable-auto=false",
    "gh pr merge 41 -R --disable-auto",
    "gh pr merge 41 42",
];

/// The lines of `gh pr merge` and of `gh pr review` that are refused as
/// unread, each with what the guard cannot place in it.
pub(super) const UNREAD: [(&str, Refusal); 14] = [
    ("gh pr review 41 -c=true", Refusal::UnreadOption),
    (
        "gh pr merge 41 --disable-auto --squash",
        Refusal::UnreadOption,
    ),
    (
        "gh pr merge 41 --auto --disable-auto",
        Refusal::UnreadOption,
    ),
    ("gh pr merge 41 --squash --help", Refusal::UnreadOption),
    ("gh pr merge 41 --disable-auto -R", Refusal::UnreadOption),
    (
        "gh pr merge 41 --subject --disable-auto",
        Refusal::UnreadOption,
    ),
    (
        "gh pr merge --disable-auto --disable-auto=false",
        Refusal::UnreadOption,
    ),
    ("gh pr merge 41 --disable-auto -", Refusal::UnreadOption),
    ("gh pr merge 41 42 --disable-auto", Refusal::UnreadWord),
    ("gh pr merge 41 '' --help", Refusal::UnreadWord),
    (
        "gh pr review 41 --comment --bdy 'a note'",
        Refusal::UnreadOption,
    ),
    ("gh pr review 41 -c -x", Refusal::UnreadOption),
    (
        "gh pr review 41 --comment=true -b 'a note'",
        Refusal::UnreadOption,
    ),
    (
        "gh pr review 41 42 --comment -b 'a note'",
        Refusal::UnreadWord,
    ),
];

/// The lines of `gh pr review` that are refused as an approval.
pub(super) const APPROVED: [&str; 14] = [
    "gh pr review --approve",
    "gh pr review 41 --approve",
    "gh pr review 41 -a",
    "gh pr review 41 -a -b 'reads well'",
    "gh pr review 41 -ab 'reads well'",
    "gh pr review 41 --approve=true",
    "gh pr review 41 -a=true",
    "gh pr review -R o/r 41 --body 'reads well' --approve",
    "gh pr --approve review 41",
    "gh --approve 41 pr review",
    "gh pr review 41 -b --body --approve",
    "gh pr review 41 -F notes.md -a",
    "gh pr '' review --approve",
    "gh pr review 41 42 --approve --frobnicate",
];

/// A merge made by `gh pr merge` is refused unless it turns an armed merge
/// off or prints its help.
///
/// Scenario: the members are the 27 lines of `MERGED`: the command alone
/// and with a pull request named by number, address and branch; with each
/// way to merge, at once, armed and with an administrator's rights; with
/// its options that take a value; with `--repo` or `-R` before the
/// command's words and between them, with an option of the command
/// before `pr`, alone and with a word after it, and with `pr` twice, the
/// first as an option's value; with an empty word between the command's
/// words and before them; with a variable set for it, by a path and in
/// capitals; behind two wrapping words, as the script of a shell and
/// after another command; `--disable-auto` with the value `false`, and as
/// the value of `-R`; and two pull requests.
///
/// Expected behavior:
/// - each line is refused as a merge by hand.
#[test]
fn a_merge_by_gh_is_refused_unless_it_turns_one_off_or_prints_its_help() {
    for line in MERGED {
        assert_eq!(on_topic(line), Some(Refusal::MergedByHand), "{line}");
    }
}

/// `gh pr merge` goes ahead where it turns an armed merge off, and where it
/// prints its help.
///
/// Scenario: `gh pr merge` with `--disable-auto`: alone, with a pull
/// request before it and after it, with `-R` and its value, with `--repo`
/// and `=`, and with `--repo` between the command's two words; then with
/// `--help` and with `-h`, alone and beside a pull request.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn turning_an_armed_merge_off_and_the_help_of_the_merge_go_ahead() {
    for line in [
        "gh pr merge --disable-auto",
        "gh pr merge 41 --disable-auto",
        "gh pr merge --disable-auto 41",
        "gh pr merge --disable-auto 41 -R o/r",
        "gh pr merge 41 --repo=o/r --disable-auto",
        "gh pr --repo o/r merge 41 --disable-auto",
        "gh pr merge --help",
        "gh pr merge -h",
        "gh pr merge 41 --help",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A call of `gh pr merge` or of `gh pr review` that holds what the guard
/// cannot place is refused as unread, and says what it cannot place.
///
/// Scenario: the members are the 14 lines of `UNREAD`. `gh pr merge` that
/// turns an armed merge off or prints its help, with a way to merge beside
/// it, with `--auto`, with `-R` and no value, after an option of the merge
/// that takes a value, with the option given a
/// value after it was given none, with a lone dash, with a second pull
/// request and with an empty word beside the one. `gh pr review` that
/// comments, with an option misspelt, with a short option that the command
/// does not have, with a value given to an option that takes none, by its
/// long name and by its short one, and
/// with a second pull request.
///
/// Expected behavior:
/// - each line is refused, as holding an option that the guard cannot
///   place or a word where the command takes none, as `UNREAD` says.
#[test]
fn a_call_of_merge_or_review_that_the_guard_cannot_place_is_unread() {
    for (line, refusal) in UNREAD {
        assert_eq!(on_topic(line), Some(refusal), "{line}");
    }
}

/// A review that approves is refused, by either spelling of its option.
///
/// Scenario: the members are the 14 lines of `APPROVED`: `--approve` and
/// `-a`, with and without a pull request; `-a` before `-b` and in one
/// cluster with it; each with `=true`; after a body, after a body's file
/// and after `-R`; before the command's words; after `-b` whose value
/// is the word `--body`, so that `--approve` is an option; with an empty
/// word between the command's words; and beside a second pull request and
/// an option that the command does not have.
///
/// Expected behavior:
/// - each line is refused as an approval by hand.
#[test]
fn a_review_that_approves_is_refused_by_either_spelling() {
    for line in APPROVED {
        assert_eq!(on_topic(line), Some(Refusal::ApprovedByHand), "{line}");
    }
}

/// A review that comments or asks for changes goes ahead, and so does one
/// in which the approving word is a value and no option.
///
/// Scenario: `gh pr review` with no option; with `--comment` and `-c`;
/// with `--request-changes` and `-r`, a body on the line and in a file;
/// with its help; then lines in which `--approve` or `-a` is the value of
/// `--body`, of `-b`, of `--body-file` and of `--repo`, the `a` stands in
/// a cluster after `b` or `F`, whose value it is, a repository given in
/// one word with `-R` holds an `a`, the word stands inside a quoted body,
/// and it stands after `--`, where it names the pull request.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn a_review_that_comments_or_asks_for_changes_goes_ahead() {
    for line in [
        "gh pr review 41",
        "gh pr review 41 --comment --body 'a note on the reader'",
        "gh pr review 41 -c -b 'a note on the reader'",
        "gh pr review 41 --request-changes -b 'the test cannot fail'",
        "gh pr review 41 -r -F notes.md",
        "gh pr review --help",
        "gh pr review 41 -h",
        "gh pr review 41 -c --body --approve",
        "gh pr review 41 -c -b -a",
        "gh pr review 41 -rba",
        "gh pr review 41 -rFa.md",
        "gh pr review 41 -r --body-file -a",
        "gh pr review 41 -c -Rarea/part -b x",
        "gh pr review 41 -c --repo -a -b x",
        "gh pr review 41 --comment -b 'I would not --approve this'",
        "gh pr review -c -b 'a note' -- --approve",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// Every option that the manual of `gh pr review` gives is one that the
/// guard places, with a value where it takes one.
///
/// Scenario: the members are the six options that take no value and do not
/// approve, and the six that take one, written out here. Each of the first
/// stands in a review beside a body; each of the second stands before the
/// word `--frobnicate`, which is then its value, and once more as the last
/// word, with no value.
///
/// Expected behavior:
/// - each line with an option of the first kind goes ahead;
/// - each line with an option of the second kind and its value goes
///   ahead, the value being no option;
/// - with no value, it is refused as an option that the guard cannot
///   place.
#[test]
fn every_option_of_a_review_is_placed_with_its_value() {
    for flag in ["-c", "--comment", "-r", "--request-changes", "--help", "-h"] {
        let line = format!("gh pr review 41 {flag} -b 'a note'");
        assert_eq!(on_topic(&line), None, "{line}");
    }
    for valued in ["-b", "--body", "-F", "--body-file", "-R", "--repo"] {
        let line = format!("gh pr review 41 -c {valued} --frobnicate");
        assert_eq!(on_topic(&line), None, "{line}");
        let line = format!("gh pr review 41 -c {valued}");
        assert_eq!(on_topic(&line), Some(Refusal::UnreadOption), "{line}");
    }
}

/// The words of a command are found where they may stand, and a word that
/// stands where no command word may is none.
///
/// Scenario: lines that hold `pr` and `merge` with another command of `gh`
/// between them or before them, as an option's value where the command is
/// already found, in the other order, or as one quoted word; then every
/// command of `gh` that a change is shipped by, some with `merge` or
/// `review` among their own words, and two with an option that neither
/// `pr merge`, `pr review` nor `api` has.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn the_other_commands_of_gh_go_ahead() {
    for line in [
        "gh pr comment merge",
        "gh pr comment 41 --body merge",
        "gh pr comment 41 -b 'gh pr merge 41'",
        "gh pr -R o/r view merge",
        "gh -R pr view merge",
        "gh -R o/r issue pr merge",
        "gh issue pr merge",
        "gh merge pr 41",
        "gh 'pr merge' 41",
        "gh pr list --search merge",
        "gh issue list --label review",
        "gh search prs api",
        "gh pr view 41 --json mergeable,reviewDecision",
        "gh pr checks 41 --watch --interval 30",
        "gh pr diff 41",
        "gh pr create --base main --head topic --title 'fix(hooks): merge the two readers' --body-file b.md",
        "gh pr edit 41 --body-file b.md --add-label review",
        "gh pr ready 41",
        "gh pr close 41 --delete-branch",
        "gh pr update-branch 41",
        "gh run list --commit 0123abc",
        "gh run view 9 --log-failed",
        "gh run rerun 9 --failed",
        "gh auth status",
        "git commit -m 'fix(hooks): the guard refuses gh pr merge'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}
