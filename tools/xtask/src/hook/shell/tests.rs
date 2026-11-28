// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard's decisions, each on a command line as an agent writes it:
//! `cargo.rs` a whole tier, `nextest.rs` nextest's own options before its
//! subcommand, `git.rs` git's hooks, `push.rs` a push, `gh.rs` a merge and
//! an approving review by `gh`'s own commands, `api.rs` the same and a
//! dismissal by `gh api`, `reads.rs` how a call of `gh` is read where two
//! readings would part, `document.rs` a query as a GraphQL document,
//! `bound.rs` how much of what a line feeds its calls read, `found.rs`
//! where a line holds its command, `behind.rs` a command behind `xargs`,
//! `find` or a script, with the wrapping words of `shapes.rs`, `plain.rs`
//! which lines are judged at all.

mod api;
mod behind;
mod bound;
mod cargo;
mod document;
mod found;
mod gh;
mod git;
mod nextest;
mod plain;
mod push;
mod reads;
mod shapes;

use super::{Refusal, judge, judged, whole};

/// What the guard's reader finds in `command` with `branch` checked out,
/// whether or not the plain test judges the line, so that a line said to go
/// ahead goes ahead by the reader's own word. It fails for a refusal that
/// the plain test would keep from the reader, since the shim would pass
/// that line, and where the guard as a whole answers otherwise than the
/// reader behind the plain test.
fn on(command: &str, branch: Option<&str>) -> Option<Refusal> {
    let found = whole(command, branch);
    let behind = found.clone().filter(|_| judged(command));
    assert_eq!(judge(command, branch), behind, "{command}");
    assert!(
        judged(command) || matches!(found, None | Some(Refusal::Unread)),
        "the plain test does not judge `{command}`"
    );
    found
}

/// What the reader finds in `command` with the branch `topic` checked out.
fn on_topic(command: &str) -> Option<Refusal> {
    on(command, Some("topic"))
}

/// The refusal of a hook skipped by `option`.
fn skipped(option: &str) -> Refusal {
    Refusal::SkippedHook(option.to_owned())
}

/// The refusal of a push forced by `word`.
fn forced(word: &str) -> Refusal {
    Refusal::ForcedPush(word.to_owned())
}

/// Every command line that the files of this folder list as refused.
fn refused() -> Vec<&'static str> {
    let mut lines = cargo::WHOLE_VERIFY.to_vec();
    lines.extend(cargo::WHOLE_TESTS);
    lines.extend(cargo::WRAPPED_TESTS.iter().map(|(line, _)| *line));
    lines.extend(git::SKIPPED.iter().map(|(line, _)| *line));
    lines.extend(git::MOVED);
    lines.extend(git::ALIASED.iter().map(|(line, _)| *line));
    lines.extend(git::CONFIGURED.iter().map(|(line, _)| *line));
    lines.extend(push::TO_MAIN);
    lines.extend(push::FORCED.iter().map(|(line, _)| *line));
    lines.extend(gh::MERGED);
    lines.extend(gh::APPROVED);
    lines.extend(gh::UNREAD.iter().map(|(line, _)| *line));
    lines.extend(api::MERGED);
    lines.extend(api::APPROVED);
    lines.extend(api::DISMISSED);
    lines.extend(api::UNREAD.iter().map(|(line, _)| *line));
    lines
}

/// Each refusal says what happened and what to run instead.
///
/// Scenario: each of the sixteen refusals.
///
/// Expected behavior:
/// - a whole `verify` names `cargo xtask verify`;
/// - a whole run of tests names `cargo xtask verify --tests` and `-p`;
/// - a skipped hook names the option to leave out;
/// - moved hooks name the one value this repository sets;
/// - a push to `main` names a push of the branch;
/// - a push that names no branch says to name it;
/// - a forced push names a commit on top;
/// - a line that is not read says to run its commands one at a time;
/// - an alias made on the line says to run the command by its own name;
/// - a configuration that the guard does not read says to run git without
///   it;
/// - a merge by hand names `cargo xtask land` and the skill `shipping`;
/// - an approval by hand is left to a person, and names `cargo xtask land`;
/// - a dismissal by hand is left to a person, once the review is answered;
/// - a call of `gh` with an option that the guard cannot place says to
///   write each option as the manual gives it;
/// - one with a word where its command takes none says to give one pull
///   request or one path;
/// - one whose query or body the line does not hold says to give it on
///   the line, in a field or a here-document.
#[test]
fn each_refusal_says_what_to_run_instead() {
    assert_eq!(
        Refusal::WholeVerify.says(),
        "`cargo xtask verify --all` runs every stage over the whole workspace, which is CI's run. Run `cargo xtask verify`, which judges what the change affects."
    );
    assert_eq!(
        Refusal::WholeTests("cargo test".to_owned()).says(),
        "`cargo test` here runs every test of the workspace, which is CI's run. Run `cargo xtask verify --tests`, which runs every test of each crate the change touches, or name one crate, as in `cargo nextest run -p xtask`."
    );
    assert_eq!(
        Refusal::SkippedHook("-n".to_owned()).says(),
        "`-n` skips git's own hooks, which judge a change before it leaves the machine. Run the same command without `-n`, and mend what the hook reports."
    );
    assert_eq!(
        Refusal::MovedHooks.says(),
        "The command moves `core.hooksPath`, and git would then run no hook of this repository. Run the git command without it; the one value this repository sets is `git config core.hooksPath tools/xtask/hooks`."
    );
    assert_eq!(
        Refusal::PushToMain.says(),
        "The push writes to `main`, which moves by a merged pull request alone. Push the branch of the change, as in `git push origin HEAD:<branch>`, and open a pull request."
    );
    assert_eq!(
        Refusal::PushUnnamed.says(),
        "The push names no branch, and the branch that is checked out could not be read, so it may write to `main`. Name the branch, as in `git push origin HEAD:<branch>`."
    );
    assert_eq!(
        Refusal::ForcedPush("--force".to_owned()).says(),
        "`--force` forces the push, which rewrites commits that a review has read. Add a commit on top and run `git push` without it; to take in `main`, run `git merge origin/main`."
    );
    assert_eq!(
        Refusal::Unread.says(),
        "The command nests `$(…)`, backticks or shells deeper than the guard reads, so it is refused unread. Run its inner commands one at a time."
    );
    assert_eq!(
        Refusal::Aliased("alias.p=push".to_owned()).says(),
        "`alias.p=push` makes an alias of git on the line, which hides the command that it runs from the guard. Run the command by its own name."
    );
    assert_eq!(
        Refusal::OwnConfig("GIT_CONFIG_GLOBAL".to_owned()).says(),
        "`GIT_CONFIG_GLOBAL` gives git a configuration that the guard does not read, and it may move `core.hooksPath`. Run the git command without it."
    );
    assert_eq!(
        Refusal::MergedByHand.says(),
        "The command merges a pull request by hand, or arms its merge, and a change reaches `main` by `cargo xtask land` alone. Run `cargo xtask land <n>`, which judges the pull request and merges what nothing holds, as the skill `shipping` says."
    );
    assert_eq!(
        Refusal::ApprovedByHand.says(),
        "The command approves a pull request, and an agent approves nothing. Leave an approval to a person, who gives it in GitHub; a change lands by `cargo xtask land <n>`, on its recorded reads."
    );
    assert_eq!(
        Refusal::DismissedByHand.says(),
        "The command dismisses a review, and an agent dismisses nothing. Answer the review, and leave its dismissal to a person, who makes it in GitHub."
    );
    assert_eq!(
        Refusal::UnreadOption.says(),
        "The call of `gh` holds an option that the guard cannot place: one that it does not know for the call's command, one that lacks its value, or one that is given a value and takes none. Write each option by its whole name as the manual of `gh` gives it, with its value, and leave out what the manual does not give."
    );
    assert_eq!(
        Refusal::UnreadWord.says(),
        "The call of `gh` holds a word where its command takes none, so the guard cannot tell what the call does. Give the command its options and one pull request, or one path, and no other word."
    );
    assert_eq!(
        Refusal::UnreadBody.says(),
        "The call of `gh` takes a query, a body or a review's event from where the line does not show it, and it could merge a pull request, approve one or dismiss a review. Give it on the line itself: in a field, as in `-f query='…'` or `-f event=COMMENT`, or in a here-document that the call reads with `--input -`."
    );
}
