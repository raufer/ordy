// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a stop asks of a branch whose work is not on `main`, once `verify`
//! has found nothing: to commit what no commit holds, and then to ship
//! what no remote branch holds ([`owed`]).
//!
//! | The checkout | What the agent is asked |
//! |---|---|
//! | `main`, or a head on no branch | nothing, and git is asked nothing more |
//! | an operation of git half done ([`IN_PROGRESS`]) | nothing |
//! | no `origin/main` to compare with, or another answer that git does not give | nothing |
//! | a branch whose tree holds paths that no commit holds | to commit them, and then to ship |
//! | a branch with a clean tree, which holds a commit that no remote branch holds, and whose tree is not `origin/main`'s | to ship |
//! | any other, a branch that is pushed among them | nothing |
//!
//! A harness has its agent commit and push only when it is asked to. On a
//! branch other than `main` this hook is who asks, so that a finished
//! change does not stay in the working tree: each ask names the skill that
//! holds the steps, `.agents/skills/shipping/SKILL.md`, and says when to do
//! nothing and say so. A branch that is pushed is asked nothing, since the
//! checkout may be a reader's of somebody else's change; the skill's steps
//! are what take a pushed branch on.
//!
//! An ask is the hook's own words and two counts. It carries no name and no
//! text that a branch can set, its own name least of all: a pull request's
//! branch is named by whoever opened it, and what a hook says is read as
//! the repository's own voice.
//!
//! Each is asked once for each state of the tree. The state asked about
//! last is kept under the build folder, in a folder named for the
//! checkout's own path ([`kept`]), so that two checkouts that build into
//! one folder do not write over each other's: for a commit, the head and
//! the paths that differ from it, each with its two status letters, as
//! `git status --porcelain` prints them; for shipping, the head. So an edit
//! to a file that had already changed is the same state, and asks nothing
//! again, and a build folder that was removed costs one ask more. The tree
//! that has landed is told by its own tree being `origin/main`'s, as a
//! squash leaves it, and `origin/main` and the remote branches are those
//! that the checkout last fetched: nothing here reaches the network.
//!
//! An ask is a nudge, and holds nothing: the turn goes on once, and the
//! next stop ends it. Where git gives no answer, or the state cannot be
//! kept, nothing is asked.

use std::path::{Component, Path, PathBuf};

use crate::context::Context;
use crate::hook::event::Reply;
use crate::hook::git;
use crate::system::System;

/// What git leaves in its own folder while an operation is half done, each
/// by the path that `git rev-parse --git-path` is asked for: the heads of a
/// merge, of a cherry-pick and of a revert, the log of a bisect, the two
/// folders of a rebase, and the folder of a sequence of picks or reverts,
/// which stands between two of its commits, when no head of one does. A
/// file, or a folder that holds something.
pub const IN_PROGRESS: [&str; 7] = [
    "MERGE_HEAD",
    "CHERRY_PICK_HEAD",
    "REVERT_HEAD",
    "BISECT_LOG",
    "rebase-merge",
    "rebase-apply",
    "sequencer",
];

/// The folder, under the hooks' folder of the build folder, that holds a
/// folder for each checkout.
pub const ASKED: &str = "asked";

/// The file, in a checkout's folder there, that holds the state that a
/// commit was last asked for.
pub const COMMIT_ASKED: &str = "commit";

/// The file, beside it, that holds the head that shipping was last asked
/// for.
pub const SHIP_ASKED: &str = "ship";

/// What each ask says of the skill that holds the steps.
const SKILL: &str = "Open the skill `shipping`, `.agents/skills/shipping/SKILL.md`, and follow it";

/// Holds what git says of a checkout on a branch other than `main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// Whether an operation of git is half done.
    pub half_done: bool,
    /// The commit at the head.
    pub head: String,
    /// The paths that differ from the head, each with its two status
    /// letters, as `git status --porcelain` prints them; empty when the
    /// tree is clean.
    pub status: String,
    /// Whether the head's tree is `origin/main`'s.
    pub landed: bool,
    /// How many commits the head holds that no remote branch holds.
    pub unpushed: u64,
}

/// Names what a branch still owes before its change is on `main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owed {
    /// Its tree holds paths that no commit holds.
    Commit {
        /// The commit at its head.
        head: String,
        /// The paths that differ from the head, as [`Standing::status`]
        /// holds them.
        status: String,
    },
    /// Its tree is clean, and it holds commits that no remote branch holds.
    Ship {
        /// The commit at its head.
        head: String,
        /// How many commits it holds that no remote branch holds.
        unpushed: u64,
    },
}

impl Owed {
    /// Returns the state that the ask is of: what is kept, so that the
    /// same state is asked about once.
    #[must_use]
    pub fn state(&self) -> String {
        match self {
            Self::Commit { head, status } => format!("{head}\n{status}"),
            Self::Ship { head, .. } => head.clone(),
        }
    }

    /// Returns the name of the file that keeps the state asked about last.
    #[must_use]
    pub const fn file(&self) -> &'static str {
        match self {
            Self::Commit { .. } => COMMIT_ASKED,
            Self::Ship { .. } => SHIP_ASKED,
        }
    }

    /// Returns what the agent is asked, in full sentences: what is the
    /// case, what to do, and when to do nothing and say so. It holds the
    /// hook's own words and a count, and nothing that the branch names.
    #[must_use]
    pub fn says(&self) -> String {
        match self {
            Self::Commit { status, .. } => format!(
                "`cargo xtask verify --fast` found nothing, and this branch holds {} path(s) that no commit holds. A finished change on a branch is yours to commit and to take to `main`, and you are asked to here. {SKILL} from its first step. Where the work is not finished, a path is left out on purpose, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each state of the tree.",
                status.lines().count()
            ),
            Self::Ship { unpushed, .. } => format!(
                "`cargo xtask verify --fast` found nothing, and this branch holds {unpushed} commit(s) that no remote branch holds. A change on a branch is done once it is on `main`, and you are asked to take it there. {SKILL} from the step that the branch stands at. Where the change has landed, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each commit."
            ),
        }
    }
}

/// Returns what the checkout still owes, or `None` where nothing is asked:
/// with an operation half done, and on a branch whose every commit some
/// remote branch holds or whose tree has landed.
#[must_use]
pub fn owed(standing: &Standing) -> Option<Owed> {
    if standing.half_done {
        return None;
    }
    if !standing.status.is_empty() {
        return Some(Owed::Commit {
            head: standing.head.clone(),
            status: standing.status.clone(),
        });
    }
    (standing.unpushed > 0 && !standing.landed).then(|| Owed::Ship {
        head: standing.head.clone(),
        unpushed: standing.unpushed,
    })
}

/// Returns the file that keeps the state that `owed` was last asked about
/// in the checkout at `root`: under `scratch`, the hooks' folder of the
/// build folder, in a folder that the checkout's own path names, part by
/// part, so that each checkout that builds into the folder has its own.
#[must_use]
pub fn kept(scratch: &Path, root: &Path, owed: &Owed) -> PathBuf {
    let mut file = scratch.join(ASKED);
    for part in root.components() {
        match part {
            Component::Normal(name) => file.push(name),
            Component::Prefix(_)
            | Component::RootDir
            | Component::CurDir
            | Component::ParentDir => {}
        }
    }
    file.join(owed.file())
}

/// Answers a stop at which `verify` found nothing: the ask that the
/// checkout of `context` owes, once for each state, or nothing.
#[must_use]
pub fn answer(context: &Context, system: &dyn System) -> Reply {
    let Some(owed) = read(system, &context.root).as_ref().and_then(owed) else {
        return Reply::Silent;
    };
    let kept = kept(&context.scratch("hook"), &context.root, &owed);
    let state = owed.state();
    if system.read(&kept).is_ok_and(|asked| asked == state) {
        return Reply::Silent;
    }
    // An ask whose state cannot be kept would come again at every stop.
    match system.write(&kept, &state) {
        Ok(()) => Reply::Asked(owed.says()),
        Err(_) => Reply::Silent,
    }
}

/// Reads what git says of the checkout at `root`. The branch is asked
/// first: on `main`, and with a head on no branch, git is asked nothing
/// more. `None` there, and where git gives no answer.
fn read(system: &dyn System, root: &Path) -> Option<Standing> {
    if git::branch(system, root)? == git::MAIN {
        return None;
    }
    let mut asked = vec!["rev-parse"];
    for path in IN_PROGRESS {
        asked.extend(["--git-path", path]);
    }
    let paths = git::printed(system, root, &asked)?;
    let paths: Vec<&str> = paths.lines().collect();
    if paths.len() != IN_PROGRESS.len() {
        return None;
    }
    let half_done = paths.iter().any(|path| {
        let left = root.join(path);
        system.read(&left).is_ok() || !system.list(&left).is_empty()
    });
    let ids = git::printed(
        system,
        root,
        &[
            "rev-parse",
            "HEAD^{commit}",
            "HEAD^{tree}",
            "origin/main^{tree}",
        ],
    )?;
    let ids: Vec<&str> = ids.lines().collect();
    let [head, tree, main] = ids.as_slice() else {
        return None;
    };
    let status = git::printed(
        system,
        root,
        &["status", "--porcelain", "--untracked-files=all"],
    )?;
    let unpushed = git::printed(
        system,
        root,
        &["rev-list", "--count", "HEAD", "--not", "--remotes"],
    )?;
    Some(Standing {
        half_done,
        head: (*head).to_owned(),
        status,
        landed: tree == main,
        unpushed: unpushed.trim().parse().ok()?,
    })
}

#[cfg(test)]
mod tests;
