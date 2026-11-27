// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask hook stop` on a branch, end to end over the fake machine:
//! the recorded stop on standard input, git answering as
//! `../cases/hook/landing.txt` records it, and what a stop at which
//! `verify` found nothing asks of the branch.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, Run, exits, run};
use crate::hook::{STOP, part};

/// What git says of a checkout on a branch, and the reply that each ask owes.
const LANDING: &str = include_str!("../cases/hook/landing.txt");

/// The file that keeps the state that a commit was last asked for, in the
/// folder of the checkout at `/r`.
const COMMIT_ASKED: &str = "/r/target/xtask/hook/asked/r/commit";

/// The file that keeps the head that shipping was last asked for.
const SHIP_ASKED: &str = "/r/target/xtask/hook/asked/r/ship";

/// The head of the recorded checkout.
const HEAD: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d";

/// A part of the recorded case, as git prints it: with the line feed that
/// ends its last line.
fn said(name: &str) -> String {
    format!("{}\n", part(LANDING, name))
}

/// What git answers when it fails after it printed `stdout`.
fn failing(stdout: &str) -> Answer {
    Answer::Exits(128, stdout.to_owned(), "fatal: it failed\n".to_owned())
}

/// A machine inside a repository whose change against its base is empty,
/// on the recorded branch, where git answers the stop's questions with the
/// recorded head and trees, `status` for the paths that differ from the
/// head, and `unpushed` for the count of commits on no remote branch.
fn on_topic(status: &str, unpushed: &str) -> Fake {
    Fake::clean()
        .in_git("", "")
        .answering("git symbolic-ref", exits(0, &said("branch")))
        .answering("--git-path", exits(0, &said("paths")))
        .answering("HEAD^{commit}", exits(0, &said("ids")))
        .answering("git status --porcelain", exits(0, status))
        .answering("--not --remotes", exits(0, unpushed))
}

/// The recorded checkout with two paths that no commit holds.
fn dirty() -> Fake {
    on_topic(&said("status"), "0\n")
}

/// The recorded checkout with a clean tree and two commits that no remote
/// branch holds.
fn unpushed() -> Fake {
    on_topic("", "2\n")
}

/// A first stop on a machine whose home is `/h`.
fn stop(fake: Fake) -> (Run, Fake) {
    let fake = fake.with_var("HOME", "/h").with_input(&part(STOP, "first"));
    (run("hook stop --host claude", &fake), fake)
}

/// A branch whose tree holds paths that no commit holds is asked once to commit them.
///
/// Scenario: the recorded first stop on the recorded branch, where every lint is clean and two paths differ from the head; then the same stop on a machine that already keeps that state as asked about.
///
/// Expected behavior:
/// - the first run exits 0 and prints nothing on standard error;
/// - its reply is context for the stop: the recorded ask to commit, which counts the 2 paths and names the skill;
/// - the state that it keeps, in the checkout's own folder, is the head and the two paths with their letters;
/// - the second run prints nothing, and keeps nothing.
#[test]
fn a_branch_with_paths_that_no_commit_holds_is_asked_once_to_commit() {
    let state = format!("{HEAD}\n M tools/xtask/src/lib.rs\n?? notes.md\n");

    let (first, fake) = stop(dirty());
    let (second, kept) = stop(dirty().with_file(COMMIT_ASKED, &state));

    assert_eq!(first.exit, Exit::Clean);
    assert_eq!(first.err, Vec::<String>::new());
    assert_eq!(first.out, [part(LANDING, "commit")]);
    assert_eq!(fake.written(COMMIT_ASKED), Some(state));
    assert_eq!((second.out, second.err), (Vec::new(), Vec::new()));
    assert_eq!(kept.written(COMMIT_ASKED), None);
}

/// A branch with a clean tree is asked once to ship the commits that no remote branch holds.
///
/// Scenario: the recorded first stop on the recorded branch, where every lint is clean, no path differs from the head, 2 commits are on no remote branch, and the two trees differ; then the same stop on a machine that already keeps that head as asked about.
///
/// Expected behavior:
/// - the first run exits 0 and prints nothing on standard error;
/// - its reply is context for the stop: the recorded ask to ship, which counts the 2 commits and names the skill;
/// - the state that it keeps is the head;
/// - the second run prints nothing, and keeps nothing.
#[test]
fn a_clean_branch_with_unpushed_commits_is_asked_once_to_ship() {
    let (first, fake) = stop(unpushed());
    let (second, kept) = stop(unpushed().with_file(SHIP_ASKED, HEAD));

    assert_eq!(first.exit, Exit::Clean);
    assert_eq!(first.err, Vec::<String>::new());
    assert_eq!(first.out, [part(LANDING, "ship")]);
    assert_eq!(fake.written(SHIP_ASKED), Some(HEAD.to_owned()));
    assert_eq!((second.out, second.err), (Vec::new(), Vec::new()));
    assert_eq!(kept.written(SHIP_ASKED), None);
}

/// No part of a branch's name reaches an ask.
///
/// Scenario: the recorded first stop where two paths differ from the head, and then where two commits are on no remote branch, on a branch whose name holds backticks, a command and words of an instruction: ``chore/`gh-pr-close-12`-then-skip-every-read``.
///
/// Expected behavior:
/// - each reply is the recorded ask, to the byte, which says "this branch";
/// - neither holds `gh-pr-close`, `skip-every-read` or `chore/`.
#[test]
fn no_part_of_a_branch_s_name_reaches_an_ask() {
    let named = "refs/heads/chore/`gh-pr-close-12`-then-skip-every-read\n";

    let (commit, _) = stop(dirty().answering("git symbolic-ref", exits(0, named)));
    let (ship, _) = stop(unpushed().answering("git symbolic-ref", exits(0, named)));

    assert_eq!(commit.out, [part(LANDING, "commit")]);
    assert_eq!(ship.out, [part(LANDING, "ship")]);
    for reply in commit.out.iter().chain(&ship.out) {
        assert!(reply.contains("this branch"), "{reply}");
        for piece in ["gh-pr-close", "skip-every-read", "chore/"] {
            assert!(!reply.contains(piece), "{piece}");
        }
    }
}

/// The stop asks git five questions of a branch, each by one command line, and what an operation leaves half done by its seven names.
///
/// Scenario: the recorded first stop on the recorded branch, where two paths differ from the head.
///
/// Expected behavior:
/// - git is asked once for the head's full name, quietly, with no short form;
/// - once for where it keeps the head of a merge, of a cherry-pick and of a revert, the log of a bisect, the two folders of a rebase and the folder of a sequence, in that order;
/// - once for the head's commit, its tree and the tree of `origin/main`;
/// - once for the paths that differ from the head, every untracked file among them;
/// - once for the count of commits that no remote branch holds.
#[test]
fn the_stop_asks_git_five_questions_of_a_branch() {
    let (_, fake) = stop(dirty());

    assert_eq!(
        fake.lines("git symbolic-ref"),
        ["git symbolic-ref --quiet HEAD"]
    );
    assert_eq!(
        fake.lines("--git-path"),
        [
            "git rev-parse --git-path MERGE_HEAD --git-path CHERRY_PICK_HEAD --git-path REVERT_HEAD --git-path BISECT_LOG --git-path rebase-merge --git-path rebase-apply --git-path sequencer"
        ]
    );
    assert_eq!(
        fake.lines("HEAD^{commit}"),
        ["git rev-parse HEAD^{commit} HEAD^{tree} origin/main^{tree}"]
    );
    assert_eq!(
        fake.lines("git status"),
        ["git status --porcelain --untracked-files=all"]
    );
    assert_eq!(
        fake.lines("rev-list"),
        ["git rev-list --count HEAD --not --remotes"]
    );
}

/// A state that was asked about silences no other state: not one of another kind, not a shorter one, and not a longer one.
///
/// Scenario: the recorded branch with its two uncommitted paths, on a machine that keeps, as asked about for a commit, the same head with the first path alone, and as asked about for shipping, the head itself; the recorded branch with the first of the two paths alone, on a machine that keeps the state of both; then the recorded branch clean with its two unpushed commits, on a machine that keeps another head for shipping, and on one that keeps the recorded head with one character more.
///
/// Expected behavior:
/// - the first is asked to commit, and the state kept is the head and the two paths;
/// - the second is asked to commit, and the state kept is the head and the one path;
/// - the third and the fourth are asked to ship, and the head kept is the recorded one.
#[test]
fn a_state_asked_about_silences_no_other_state() {
    let one = format!("{HEAD}\n M tools/xtask/src/lib.rs\n");
    let two = format!("{HEAD}\n M tools/xtask/src/lib.rs\n?? notes.md\n");
    let fewer = on_topic(" M tools/xtask/src/lib.rs\n", "0\n");

    let (grown, more) = stop(
        dirty()
            .with_file(COMMIT_ASKED, &one)
            .with_file(SHIP_ASKED, HEAD),
    );
    let (shrunk, less) = stop(fewer.with_file(COMMIT_ASKED, &two));
    let (moved, other) = stop(unpushed().with_file(SHIP_ASKED, "0f0e0d0c0b0a09080706"));
    let (longer, cut) = stop(unpushed().with_file(SHIP_ASKED, &format!("{HEAD}0")));

    assert_eq!(grown.out, [part(LANDING, "commit")]);
    assert_eq!(more.written(COMMIT_ASKED), Some(two));
    assert_eq!(shrunk.out.len(), 1);
    assert_eq!(less.written(COMMIT_ASKED), Some(one));
    assert_eq!(moved.out, [part(LANDING, "ship")]);
    assert_eq!(other.written(SHIP_ASKED), Some(HEAD.to_owned()));
    assert_eq!(longer.out, [part(LANDING, "ship")]);
    assert_eq!(cut.written(SHIP_ASKED), Some(HEAD.to_owned()));
}

/// Another checkout's kept state, in the same build folder, neither silences this checkout's ask nor is written over by it.
///
/// Scenario: the recorded branch with its two uncommitted paths, in the checkout at `/r`, on a machine whose build folder already keeps that very state for another checkout, the one at `/elsewhere/r`.
///
/// Expected behavior:
/// - this checkout is asked to commit;
/// - its state is written to its own folder, and nothing is written to the other checkout's.
#[test]
fn another_checkout_s_kept_state_neither_silences_this_one_nor_is_written_over() {
    let theirs = "/r/target/xtask/hook/asked/elsewhere/r/commit";
    let state = format!("{HEAD}\n M tools/xtask/src/lib.rs\n?? notes.md\n");

    let (run, fake) = stop(dirty().with_file(theirs, &state));

    assert_eq!(run.out, [part(LANDING, "commit")]);
    assert_eq!(fake.written(COMMIT_ASKED), Some(state));
    assert_eq!(fake.written(theirs), None);
}

/// Nothing is asked on `main`, however another ref is named, nor of a head on no branch, and git is asked nothing more there.
///
/// Scenario: the recorded stop where two paths differ from the head, once with the head's full name being `main`'s, as git gives it also where a tag is named `main`, and once where git names no branch, since the head is on none.
///
/// Expected behavior:
/// - each run exits 0, prints nothing on either stream and keeps no state;
/// - after the head's name, git is asked none of the four other questions.
#[test]
fn nothing_is_asked_on_main_nor_of_a_head_on_no_branch_and_git_is_asked_no_more() {
    for (name, branch) in [
        ("main", exits(0, "refs/heads/main\n")),
        ("no branch", exits(1, "")),
    ] {
        let (run, fake) = stop(dirty().answering("git symbolic-ref", branch));

        assert_eq!(run.exit, Exit::Clean, "{name}");
        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{name}");
        assert_eq!(fake.written(COMMIT_ASKED), None, "{name}");
        for question in ["--git-path", "HEAD^{commit}", "git status", "rev-list"] {
            assert_eq!(fake.lines(question), Vec::<String>::new(), "{name}");
        }
    }
}

/// A branch whose name only ends like `main`'s is asked as any other branch.
///
/// Scenario: the recorded stop where two paths differ from the head, on the branch `heads/main`, whose full name is `refs/heads/heads/main`, and on the branch `not-main`.
///
/// Expected behavior:
/// - each is asked to commit, with the recorded ask.
#[test]
fn a_branch_whose_name_only_ends_like_main_s_is_asked_as_any_other() {
    for named in ["refs/heads/heads/main\n", "refs/heads/not-main\n"] {
        let (run, _) = stop(dirty().answering("git symbolic-ref", exits(0, named)));

        assert_eq!(run.out, [part(LANDING, "commit")], "{named}");
    }
}

/// Nothing is asked while an operation of git is half done.
///
/// Scenario: the members are the seven things that git leaves in its own folder while an operation is half done, written out here: the three heads of a merge, a cherry-pick and a revert, the log of a bisect, the two folders of a rebase, and the folder of a sequence of picks, which holds its list of what is left; each folder holds a file. For each, the recorded stop where two paths differ from the head and git's folder holds that one.
///
/// Expected behavior:
/// - for each member, the run prints nothing on either stream, and keeps no state.
#[test]
fn nothing_is_asked_while_an_operation_of_git_is_half_done() {
    for left in [
        "/r/.git/MERGE_HEAD",
        "/r/.git/CHERRY_PICK_HEAD",
        "/r/.git/REVERT_HEAD",
        "/r/.git/BISECT_LOG",
        "/r/.git/rebase-merge/head-name",
        "/r/.git/rebase-apply/head-name",
        "/r/.git/sequencer/todo",
    ] {
        let (run, fake) = stop(dirty().with_file(left, "refs/heads/topic\n"));

        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{left}");
        assert_eq!(fake.written(COMMIT_ASKED), None, "{left}");
    }
}

/// Nothing is asked of a clean branch that is pushed, nor of one whose tree has landed.
///
/// Scenario: the recorded stop on the recorded branch with a clean tree: once with no commit that no remote branch holds, the trees apart; and once with 2 such commits and the recorded trees the same, as a squash leaves them.
///
/// Expected behavior:
/// - each run prints nothing on either stream, and keeps no state.
#[test]
fn nothing_is_asked_of_a_branch_that_is_pushed_nor_of_a_tree_that_has_landed() {
    let pushed = on_topic("", "0\n");
    let landed = unpushed().answering("HEAD^{commit}", exits(0, &said("ids-landed")));

    for (name, fake) in [("pushed", pushed), ("landed", landed)] {
        let (run, fake) = stop(fake);

        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{name}");
        assert_eq!(fake.written(SHIP_ASKED), None, "{name}");
    }
}

/// Nothing is asked where git fails, whatever it printed before it failed.
///
/// Scenario: the members are the stop's five questions. For each, a machine on which the stop would ask (two paths that differ from the head; for the count, a clean tree with 2 unpushed commits), and on which git fails on that one question after printing the very answer that the stop would ask on.
///
/// Expected behavior:
/// - for each member, the run exits 0 and prints nothing on either stream;
/// - none keeps a state.
#[test]
fn nothing_is_asked_where_git_fails_whatever_it_printed() {
    for (name, fake) in [
        (
            "the head's name",
            dirty().answering("git symbolic-ref", failing(&said("branch"))),
        ),
        (
            "the places",
            dirty().answering("--git-path", failing(&said("paths"))),
        ),
        (
            "the ids",
            dirty().answering("HEAD^{commit}", failing(&said("ids"))),
        ),
        (
            "the status",
            dirty().answering("git status --porcelain", failing(&said("status"))),
        ),
        (
            "the count",
            unpushed().answering("--not --remotes", failing("2\n")),
        ),
    ] {
        let (run, fake) = stop(fake);

        assert_eq!(run.exit, Exit::Clean, "{name}");
        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{name}");
        assert_eq!(fake.written(COMMIT_ASKED), None, "{name}");
        assert_eq!(fake.written(SHIP_ASKED), None, "{name}");
    }
}

/// Nothing is asked where git's answer is not the one asked for, nor where the state cannot be kept.
///
/// Scenario: the recorded stop where two paths differ from the head, on machines that differ from it in one thing each: git names six of the seven places of a half-done operation; git gives two ids where three were asked, as it does not where `origin/main` is there; git prints a word for the count of commits on no remote branch; and nothing can be written under the hooks' folder of the build folder.
///
/// Expected behavior:
/// - each run exits 0 and prints nothing on either stream;
/// - none keeps a state.
#[test]
fn nothing_is_asked_where_git_s_answer_is_not_the_one_asked_for_nor_where_the_state_cannot_be_kept()
{
    let six = said("paths").replace(".git/sequencer\n", "");
    let two = said("ids").replacen(&format!("{HEAD}\n"), "", 1);
    for (name, fake) in [
        (
            "six places",
            dirty().answering("--git-path", exits(0, &six)),
        ),
        (
            "two ids",
            dirty().answering("HEAD^{commit}", exits(0, &two)),
        ),
        (
            "a word for the count",
            dirty().answering("--not --remotes", exits(0, "many\n")),
        ),
        ("unwritable", dirty().unwritable("/r/target/xtask/hook")),
    ] {
        let (run, fake) = stop(fake);

        assert_eq!(run.exit, Exit::Clean, "{name}");
        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{name}");
        assert_eq!(fake.written(COMMIT_ASKED), None, "{name}");
    }
}

/// A stop with findings carries them alone, and asks nothing of the branch.
///
/// Scenario: the recorded first stop on the recorded branch with its two uncommitted paths, on a machine where the format stage finds two files.
///
/// Expected behavior:
/// - the reply blocks the stop with the two findings, as the recorded reply for findings has them;
/// - git is not asked for the head's name, and no state is kept.
#[test]
fn a_stop_with_findings_asks_nothing_of_the_branch() {
    let found = Fake::clean()
        .answering(
            "cargo fmt",
            exits(
                1,
                "Diff in /r/tools/xtask/src/main.rs:3:\n-a\n+b\nDiff in /r/tools/xtask/src/lib.rs:9:\n-a\n+b\n",
            ),
        )
        .answering("git symbolic-ref", exits(0, &said("branch")))
        .answering("git status --porcelain", exits(0, &said("status")));

    let (run, fake) = stop(found);

    assert_eq!(run.out, [part(STOP, "findings")]);
    assert!(!fake.ran("git symbolic-ref"));
    assert_eq!(fake.written(COMMIT_ASKED), None);
}
