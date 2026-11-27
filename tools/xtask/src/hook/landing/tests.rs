// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a checkout still owes before its change is on `main`, decided from
//! what git says of it.

use super::{Owed, Standing, owed};

/// A branch `topic` at the head `1a2b`, with a clean tree that is not
/// `origin/main`'s, two commits ahead of it, one of them on no remote
/// branch.
fn standing() -> Standing {
    Standing {
        branch: "topic".to_owned(),
        operation: None,
        head: "1a2b".to_owned(),
        status: String::new(),
        landed: false,
        ahead: 2,
        unpushed: 1,
    }
}

/// Two paths that differ from the head, as `git status --porcelain` prints
/// them.
const STATUS: &str = " M tools/xtask/src/lib.rs\n?? notes.md\n";

/// A branch whose tree holds paths that no commit holds is asked to commit them, whatever else git says of it.
///
/// Scenario: the branch `topic` with two paths that differ from its head; then the same with nothing of its own beyond them, its tree being `origin/main`'s and no commit ahead.
///
/// Expected behavior:
/// - each owes a commit, of the branch, its head and the two paths;
/// - the ask is exactly the text below: `verify` found nothing, 2 paths, whose the change is, the skill by its name and its file, the four ways out, and how often it is asked;
/// - its state is the head and the two paths with their letters, kept in the file `asked-commit`.
#[test]
fn a_branch_with_paths_that_no_commit_holds_is_asked_to_commit() {
    let dirty = Standing {
        status: STATUS.to_owned(),
        ..standing()
    };
    let bare = Standing {
        landed: true,
        ahead: 0,
        unpushed: 0,
        ..dirty.clone()
    };
    let commit = Owed::Commit {
        branch: "topic".to_owned(),
        head: "1a2b".to_owned(),
        status: STATUS.to_owned(),
    };

    assert_eq!(owed(&dirty), Some(commit.clone()));
    assert_eq!(owed(&bare), Some(commit.clone()));
    assert_eq!(
        commit.says(),
        "`cargo xtask verify --fast` found nothing, and the branch `topic` holds 2 path(s) that no commit holds. A finished change on a branch is yours to commit and to take to `main`, and you are asked to here. Open the skill `shipping`, `.agents/skills/shipping/SKILL.md`, and follow it from its first step. Where the work is not finished, a path is left out on purpose, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each state of the tree."
    );
    assert_eq!(
        commit.state(),
        "1a2b\n M tools/xtask/src/lib.rs\n?? notes.md\n"
    );
    assert_eq!(commit.kept(), "asked-commit");
}

/// A branch with a clean tree that holds one commit or more that `origin/main` does not is asked to ship.
///
/// Scenario: the branch `topic`, clean, two commits ahead of `origin/main`, one of them on no remote branch; then the same one commit ahead, with none on no remote branch.
///
/// Expected behavior:
/// - each owes shipping, of the branch, its head and its two counts;
/// - the first ask is exactly the text below: `verify` found nothing, 2 commits and 1 of them on no remote branch, when a change is done, the skill by its name and its file, the three ways out, and how often it is asked;
/// - its state is the head alone, kept in the file `asked-ship`.
#[test]
fn a_clean_branch_that_holds_commits_which_main_does_not_is_asked_to_ship() {
    let pushed = Standing {
        ahead: 1,
        unpushed: 0,
        ..standing()
    };
    let ship = Owed::Ship {
        branch: "topic".to_owned(),
        head: "1a2b".to_owned(),
        ahead: 2,
        unpushed: 1,
    };

    assert_eq!(owed(&standing()), Some(ship.clone()));
    assert_eq!(
        owed(&pushed),
        Some(Owed::Ship {
            branch: "topic".to_owned(),
            head: "1a2b".to_owned(),
            ahead: 1,
            unpushed: 0,
        })
    );
    assert_eq!(
        ship.says(),
        "`cargo xtask verify --fast` found nothing, and the branch `topic` holds 2 commit(s) that `origin/main` does not hold, 1 of them on no remote branch. A change on a branch is done once it is on `main`, and you are asked to take it there. Open the skill `shipping`, `.agents/skills/shipping/SKILL.md`, and follow it from the step that the branch stands at. Where the change has landed, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each commit."
    );
    assert_eq!(ship.state(), "1a2b");
    assert_eq!(ship.kept(), "asked-ship");
}

/// Nothing is asked on `main`, with an operation half done, of a branch that holds nothing of its own, or of one whose tree has landed.
///
/// Scenario: a checkout with two paths that differ from its head, on `main`, and on `topic` in the middle of a merge; then `topic`, clean, with no commit ahead of `origin/main`; and `topic`, clean, two commits ahead, its tree being `origin/main`'s.
///
/// Expected behavior:
/// - each of the four owes nothing.
#[test]
fn nothing_is_asked_on_main_mid_operation_or_of_a_branch_with_nothing_to_land() {
    let dirty = Standing {
        status: STATUS.to_owned(),
        ..standing()
    };

    assert_eq!(
        owed(&Standing {
            branch: "main".to_owned(),
            ..dirty.clone()
        }),
        None
    );
    assert_eq!(
        owed(&Standing {
            operation: Some("merge"),
            ..dirty
        }),
        None
    );
    assert_eq!(
        owed(&Standing {
            ahead: 0,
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
