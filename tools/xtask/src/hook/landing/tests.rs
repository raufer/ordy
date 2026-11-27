// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a checkout still owes before its change is on `main`, decided from
//! what git says of it, and where the state asked about last is kept.

use std::path::Path;

use super::{Owed, Standing, kept, owed};

/// A branch at the head `1a2b`, with no operation half done and a clean
/// tree that is not `origin/main`'s, one of whose commits no remote branch
/// holds.
fn standing() -> Standing {
    Standing {
        half_done: false,
        head: "1a2b".to_owned(),
        status: String::new(),
        landed: false,
        unpushed: 1,
    }
}

/// Two paths that differ from the head, as `git status --porcelain` prints
/// them.
const STATUS: &str = " M tools/xtask/src/lib.rs\n?? notes.md\n";

/// A branch whose tree holds paths that no commit holds is asked to commit them, whatever else git says of it.
///
/// Scenario: a branch with two paths that differ from its head; then the same with nothing else of its own, its tree being `origin/main`'s and every commit on a remote branch.
///
/// Expected behavior:
/// - each owes a commit, of its head and the two paths;
/// - the ask is exactly the text below: `verify` found nothing, "this branch" and its 2 paths, whose the change is, the skill by its name and its file, the four ways out, and how often it is asked;
/// - its state is the head and the two paths with their letters, kept in the file `commit`.
#[test]
fn a_branch_with_paths_that_no_commit_holds_is_asked_to_commit() {
    let dirty = Standing {
        status: STATUS.to_owned(),
        ..standing()
    };
    let bare = Standing {
        landed: true,
        unpushed: 0,
        ..dirty.clone()
    };
    let commit = Owed::Commit {
        head: "1a2b".to_owned(),
        status: STATUS.to_owned(),
    };

    assert_eq!(owed(&dirty), Some(commit.clone()));
    assert_eq!(owed(&bare), Some(commit.clone()));
    assert_eq!(
        commit.says(),
        "`cargo xtask verify --fast` found nothing, and this branch holds 2 path(s) that no commit holds. A finished change on a branch is yours to commit and to take to `main`, and you are asked to here. Open the skill `shipping`, `.agents/skills/shipping/SKILL.md`, and follow it from its first step. Where the work is not finished, a path is left out on purpose, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each state of the tree."
    );
    assert_eq!(
        commit.state(),
        "1a2b\n M tools/xtask/src/lib.rs\n?? notes.md\n"
    );
    assert_eq!(commit.file(), "commit");
}

/// A branch with a clean tree is asked to ship when it holds one commit or more that no remote branch holds.
///
/// Scenario: a clean branch whose tree is not `origin/main`'s, with one commit that no remote branch holds, and with three.
///
/// Expected behavior:
/// - each owes shipping, of its head and its count;
/// - the ask of three is exactly the text below: `verify` found nothing, "this branch" and its 3 commits, when a change is done, the skill by its name and its file, the three ways out, and how often it is asked;
/// - its state is the head alone, kept in the file `ship`.
#[test]
fn a_clean_branch_with_a_commit_that_no_remote_branch_holds_is_asked_to_ship() {
    let three = Owed::Ship {
        head: "1a2b".to_owned(),
        unpushed: 3,
    };

    assert_eq!(
        owed(&standing()),
        Some(Owed::Ship {
            head: "1a2b".to_owned(),
            unpushed: 1,
        })
    );
    assert_eq!(
        owed(&Standing {
            unpushed: 3,
            ..standing()
        }),
        Some(three.clone())
    );
    assert_eq!(
        three.says(),
        "`cargo xtask verify --fast` found nothing, and this branch holds 3 commit(s) that no remote branch holds. A change on a branch is done once it is on `main`, and you are asked to take it there. Open the skill `shipping`, `.agents/skills/shipping/SKILL.md`, and follow it from the step that the branch stands at. Where the change has landed, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each commit."
    );
    assert_eq!(three.state(), "1a2b");
    assert_eq!(three.file(), "ship");
}

/// Nothing is asked with an operation half done, of a branch that is pushed, or of one whose tree has landed.
///
/// Scenario: a branch with two paths that differ from its head, in the middle of an operation of git; then a clean branch whose every commit a remote branch holds; and a clean branch with a commit on no remote branch, whose tree is `origin/main`'s.
///
/// Expected behavior:
/// - each of the three owes nothing.
#[test]
fn nothing_is_asked_mid_operation_of_a_pushed_branch_or_of_a_landed_tree() {
    assert_eq!(
        owed(&Standing {
            half_done: true,
            status: STATUS.to_owned(),
            ..standing()
        }),
        None
    );
    assert_eq!(
        owed(&Standing {
            unpushed: 0,
            ..standing()
        }),
        None
    );
    assert_eq!(
        owed(&Standing {
            landed: true,
            ..standing()
        }),
        None
    );
}

/// Each checkout keeps its states in a folder of its own under the one build folder, named by the checkout's path.
///
/// Scenario: the hooks' folder of one build folder, `/b/xtask/hook`, and two checkouts that build into it, at `/work/one` and at `/work/two`; each owes a commit, and the first owes shipping too.
///
/// Expected behavior:
/// - the first checkout's commit is kept at `/b/xtask/hook/asked/work/one/commit`, and its shipping in the file `ship` beside it;
/// - the second's commit is kept at `/b/xtask/hook/asked/work/two/commit`, another file than the first's.
#[test]
fn each_checkout_keeps_its_states_in_a_folder_named_by_its_own_path() {
    let scratch = Path::new("/b/xtask/hook");
    let commit = Owed::Commit {
        head: "1a2b".to_owned(),
        status: STATUS.to_owned(),
    };
    let ship = Owed::Ship {
        head: "1a2b".to_owned(),
        unpushed: 1,
    };

    let one = kept(scratch, Path::new("/work/one"), &commit);
    let two = kept(scratch, Path::new("/work/two"), &commit);

    assert_eq!(one, Path::new("/b/xtask/hook/asked/work/one/commit"));
    assert_eq!(
        kept(scratch, Path::new("/work/one"), &ship),
        Path::new("/b/xtask/hook/asked/work/one/ship")
    );
    assert_eq!(two, Path::new("/b/xtask/hook/asked/work/two/commit"));
    assert_ne!(one, two);
}
