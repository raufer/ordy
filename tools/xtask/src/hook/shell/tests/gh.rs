// SPDX-License-Identifier: MIT OR Apache-2.0
//! `gh`'s own commands: a merge and an approving review made by hand, and
//! where the words of a command stand among its options.

use super::on_topic;
use crate::hook::shell::Refusal;

/// The lines of `gh pr merge` that are refused.
pub(super) const MERGED: [&str; 30] = [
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
    "GH_REPO=o/r gh pr merge 41",
    "/opt/homebrew/bin/gh pr merge 41",
    "GH pr merge 41",
    "env GH_HOST=github.com gh pr merge 41",
    "timeout 60 gh pr merge 41 --squash",
    "bash -c 'gh pr merge 41 --squash'",
    "git fetch origin; gh pr merge 41",
    "gh pr merge 41 --disable-auto --squash",
    "gh pr merge 41 --disable-auto=false",
    "gh pr merge 41 --auto --disable-auto",
    "gh pr merge 41 -R --disable-auto",
    "gh pr merge 41 --disable-auto -R",
    "gh pr merge 41 --subject --disable-auto",
    "gh pr merge 41 42 --disable-auto",
    "gh pr merge 41 --squash --help",
];

/// The lines of `gh pr review` that are refused.
pub(super) const APPROVED: [&str; 12] = [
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
];

/// A merge made by `gh pr merge` is refused in every form but the two that
/// merge nothing.
///
/// Scenario: the members are the 30 lines of `MERGED`: the command alone
/// and with a pull request named by number, address and branch; with each
/// way to merge, at once, armed and with an administrator's rights; with
/// its options that take a value; with `--repo` or `-R` before the
/// command's words and between them, with an option of the command
/// before `pr`, alone and with a word after it, and with `pr` twice, the
/// first as an option's value; with a variable set for it, by a path and in capitals;
/// behind two wrapping words, as the script of a shell and after another
/// command; and the form that turns an armed merge off with one more thing in it: a way
/// to merge, the value `false`, `--auto`, the option as the value of `-R`
/// and of `--subject`, `-R` with no value, a second pull request, and the
/// help beside a way to merge.
///
/// Expected behavior:
/// - each line is refused as a merge by hand.
#[test]
fn a_merge_by_gh_is_refused_in_every_form_but_the_two_that_merge_nothing() {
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

/// A review that approves is refused, by either spelling of its option.
///
/// Scenario: the members are the 12 lines of `APPROVED`: `--approve` and
/// `-a`, with and without a pull request; `-a` before `-b` and in one
/// cluster with it; each with `=true`; after a body, after a body's file
/// and after `-R`; before the command's words; and after `-b` whose value
/// is the word `--body`, so that `--approve` is an option.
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
/// then lines in which `--approve` or `-a` is the value of `--body`, of
/// `-b`, of `--body-file` and of `--repo`, the `a` stands in a cluster
/// after `b` or `F`, whose value it is, a repository given in one word
/// with `-R` holds an `a`, the word stands after `--`, and it stands
/// inside a quoted body.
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
        "gh pr review 41 -c --body --approve",
        "gh pr review 41 -c -b -a",
        "gh pr review 41 -rba",
        "gh pr review 41 -rFa.md",
        "gh pr review 41 -r --body-file -a",
        "gh pr review 41 -c -Rarea/part -b x",
        "gh pr review 41 -c --repo -a -b x",
        "gh pr review 41 -c -b x -- --approve",
        "gh pr review 41 --comment -b 'I would not --approve this'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// The words of a command are found where they may stand, and a word that
/// stands where no command word may is none.
///
/// Scenario: lines that hold `pr` and `merge` with another command of `gh`
/// between them or before them, as an option's value where the command is
/// already found, in the other order, or as one quoted word; then every
/// command of `gh` that a change is shipped by, some with `merge` or
/// `review` among their own words.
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
        "gh pr edit 41 --body-file b.md",
        "gh pr ready 41",
        "gh pr close 41",
        "gh pr update-branch 41",
        "gh run list --commit 0123abc",
        "gh run view 9 --log-failed",
        "gh run rerun 9 --failed",
        "gh auth status",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}
