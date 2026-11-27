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

/// The file that keeps the state that a commit was last asked for.
const COMMIT_ASKED: &str = "/r/target/xtask/hook/asked-commit";

/// The file that keeps the head that shipping was last asked for.
const SHIP_ASKED: &str = "/r/target/xtask/hook/asked-ship";

/// The head of the recorded checkout.
const HEAD: &str = "1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d";

/// A part of the recorded case, as git prints it: with the line feed that
/// ends its last line.
fn said(name: &str) -> String {
    format!("{}\n", part(LANDING, name))
}

/// A machine inside a repository whose change against its base is empty,
/// on the recorded branch, where git answers the stop's questions with the
/// recorded head and trees, `status` for the paths that differ from the
/// head, and the two counts.
fn on_topic(status: &str, ahead: &str, unpushed: &str) -> Fake {
    Fake::clean()
        .in_git("", "")
        .answering("git symbolic-ref", exits(0, &said("branch")))
        .answering("--git-path", exits(0, &said("paths")))
        .answering("HEAD^{commit}", exits(0, &said("ids")))
        .answering("git status --porcelain", exits(0, status))
        .answering("origin/main..HEAD", exits(0, ahead))
        .answering("--not --remotes", exits(0, unpushed))
}

/// The recorded checkout with two paths that no commit holds.
fn dirty() -> Fake {
    on_topic(&said("status"), "0\n", "0\n")
}

/// The recorded checkout with a clean tree, two commits ahead of
/// `origin/main`, one of them on no remote branch.
fn ahead() -> Fake {
    on_topic("", "2\n", "1\n")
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
/// - its reply is context for the stop: the recorded ask to commit, which names the branch, the 2 paths and the skill;
/// - the state that it keeps is the head and the two paths with their letters;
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

/// A branch with a clean tree that holds commits which `origin/main` does not is asked once to ship.
///
/// Scenario: the recorded first stop on the recorded branch, where every lint is clean, no path differs from the head, the head holds 2 commits that `origin/main` does not, 1 of them on no remote branch, and the two trees differ; then the same stop on a machine that already keeps that head as asked about.
///
/// Expected behavior:
/// - the first run exits 0 and prints nothing on standard error;
/// - its reply is context for the stop: the recorded ask to ship, which names the branch, the 2 commits, the 1 on no remote branch and the skill;
/// - the state that it keeps is the head;
/// - the second run prints nothing, and keeps nothing.
#[test]
fn a_clean_branch_ahead_of_main_is_asked_once_to_ship() {
    let (first, fake) = stop(ahead());
    let (second, kept) = stop(ahead().with_file(SHIP_ASKED, HEAD));

    assert_eq!(first.exit, Exit::Clean);
    assert_eq!(first.err, Vec::<String>::new());
    assert_eq!(first.out, [part(LANDING, "ship")]);
    assert_eq!(fake.written(SHIP_ASKED), Some(HEAD.to_owned()));
    assert_eq!((second.out, second.err), (Vec::new(), Vec::new()));
    assert_eq!(kept.written(SHIP_ASKED), None);
}

/// The stop asks git six questions of the branch, each by one command line, and what an operation leaves half done by its six names.
///
/// Scenario: the recorded first stop on the recorded branch, where two paths differ from the head.
///
/// Expected behavior:
/// - git is asked once for the branch that is checked out, quietly and by its short name;
/// - once for where it keeps the head of a merge, of a cherry-pick and of a revert, the log of a bisect and the two folders of a rebase, in that order;
/// - once for the head's commit, its tree and the tree of `origin/main`;
/// - once for the paths that differ from the head, every untracked file among them;
/// - once for the count of commits that `origin/main` does not hold, and once for the count that no remote branch holds.
#[test]
fn the_stop_asks_git_six_questions_of_the_branch() {
    let (_, fake) = stop(dirty());

    assert_eq!(
        fake.lines("git symbolic-ref"),
        ["git symbolic-ref --quiet --short HEAD"]
    );
    assert_eq!(
        fake.lines("--git-path"),
        [
            "git rev-parse --git-path MERGE_HEAD --git-path CHERRY_PICK_HEAD --git-path REVERT_HEAD --git-path BISECT_LOG --git-path rebase-merge --git-path rebase-apply"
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
        [
            "git rev-list --count origin/main..HEAD",
            "git rev-list --count HEAD --not --remotes"
        ]
    );
}

/// A state that was asked about does not silence the ask of another state, nor one ask the other.
///
/// Scenario: the recorded branch with its two uncommitted paths, on a machine that keeps, as asked about for a commit, the same head with one path alone, and as asked about for shipping, the head itself; then the recorded branch clean and ahead, on a machine that keeps another head as asked about for shipping.
///
/// Expected behavior:
/// - the first is asked to commit, and the state kept is the head and the two paths;
/// - the second is asked to ship, and the head kept is the recorded one.
#[test]
fn a_state_asked_about_does_not_silence_the_ask_of_another() {
    let one = format!("{HEAD}\n M tools/xtask/src/lib.rs\n");
    let two = format!("{HEAD}\n M tools/xtask/src/lib.rs\n?? notes.md\n");

    let (commit, grown) = stop(
        dirty()
            .with_file(COMMIT_ASKED, &one)
            .with_file(SHIP_ASKED, HEAD),
    );
    let (ship, moved) = stop(ahead().with_file(SHIP_ASKED, "0f0e0d0c0b0a09080706"));

    assert_eq!(commit.out, [part(LANDING, "commit")]);
    assert_eq!(grown.written(COMMIT_ASKED), Some(two));
    assert_eq!(ship.out, [part(LANDING, "ship")]);
    assert_eq!(moved.written(SHIP_ASKED), Some(HEAD.to_owned()));
}

/// Nothing is asked on `main`, nor of a head that is on no branch.
///
/// Scenario: the recorded stop where two paths differ from the head, once with `main` checked out, and once where git names no branch, since the head is on none.
///
/// Expected behavior:
/// - each run exits 0 and prints nothing on either stream;
/// - neither keeps a state.
#[test]
fn nothing_is_asked_on_main_nor_of_a_head_on_no_branch() {
    for (name, branch) in [("main", exits(0, "main\n")), ("no branch", exits(1, ""))] {
        let (run, fake) = stop(dirty().answering("git symbolic-ref", branch));

        assert_eq!(run.exit, Exit::Clean, "{name}");
        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{name}");
        assert_eq!(fake.written(COMMIT_ASKED), None, "{name}");
    }
}

/// Nothing is asked while an operation of git is half done.
///
/// Scenario: the members are the six things that git leaves in its own folder while an operation is half done, written out here: the three heads of a merge, a cherry-pick and a revert, the log of a bisect, and the two folders of a rebase, each of which holds a file. For each, the recorded stop where two paths differ from the head and git's folder holds that one.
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
    ] {
        let (run, fake) = stop(dirty().with_file(left, "refs/heads/topic\n"));

        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{left}");
        assert_eq!(fake.written(COMMIT_ASKED), None, "{left}");
    }
}

/// Nothing is asked of a clean branch whose tree has landed, nor of one that holds nothing of its own.
///
/// Scenario: the recorded stop on the recorded branch with a clean tree: once 2 commits ahead of `origin/main` with the recorded trees the same, as a squash leaves them; and once with the trees apart and no commit ahead.
///
/// Expected behavior:
/// - each run prints nothing on either stream, and keeps no state.
#[test]
fn nothing_is_asked_of_a_tree_that_has_landed_nor_of_a_branch_with_nothing_of_its_own() {
    let landed = ahead().answering("HEAD^{commit}", exits(0, &said("ids-landed")));
    let bare = on_topic("", "0\n", "0\n");

    for (name, fake) in [("landed", landed), ("nothing of its own", bare)] {
        let (run, fake) = stop(fake);

        assert_eq!((run.out, run.err), (Vec::new(), Vec::new()), "{name}");
        assert_eq!(fake.written(SHIP_ASKED), None, "{name}");
    }
}

/// Nothing is asked where git gives no answer, nor where the state cannot be kept.
///
/// Scenario: the recorded stop where two paths differ from the head, on machines that differ from it in one thing each: git names five of the six places of a half-done operation; git fails on the three ids, as where `origin/main` is not there; git fails on the paths that differ; git prints a word for the count of commits ahead; git prints a word for the count on no remote branch; and nothing can be written under the hooks' folder of the build folder.
///
/// Expected behavior:
/// - each run exits 0 and prints nothing on either stream;
/// - none keeps a state.
#[test]
fn nothing_is_asked_where_git_gives_no_answer_nor_where_the_state_cannot_be_kept() {
    let failed = || Answer::Exits(128, String::new(), "fatal: bad revision\n".to_owned());
    let five = said("paths").replace(".git/rebase-apply\n", "");
    for (name, fake) in [
        (
            "five places",
            dirty().answering("--git-path", exits(0, &five)),
        ),
        ("the ids", dirty().answering("HEAD^{commit}", failed())),
        (
            "the status",
            dirty().answering("git status --porcelain", failed()),
        ),
        (
            "ahead",
            dirty().answering("origin/main..HEAD", exits(0, "many\n")),
        ),
        (
            "unpushed",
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
/// - git is not asked for the branch, and no state is kept.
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
