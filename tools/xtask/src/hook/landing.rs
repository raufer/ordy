// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a stop asks of a branch whose work is not on `main`, once `verify`
//! has found nothing: to commit what no commit holds, and then to ship
//! ([`owed`]).
//!
//! | The checkout | What the agent is asked |
//! |---|---|
//! | `main`, a head on no branch, or an operation of git half done ([`IN_PROGRESS`]) | nothing |
//! | a branch whose tree holds paths that no commit holds | to commit them, and then to ship |
//! | a branch with a clean tree, which holds commits that `origin/main` does not hold, and whose tree is not `origin/main`'s | to ship |
//! | any other | nothing |
//!
//! A harness has its agent commit and push only when it is asked to. On a
//! branch other than `main` this hook is who asks, so that a finished
//! change does not stay in the working tree: each ask names the skill that
//! holds the steps, `.agents/skills/shipping/SKILL.md`, and says when to do
//! nothing and say so.
//!
//! Each is asked once for each state of the tree, and the state asked about
//! last is kept under the checkout's build folder ([`COMMIT_ASKED`],
//! [`SHIP_ASKED`]): for a commit, the head and the paths that differ from
//! it, each with its two status letters, as `git status --porcelain` prints
//! them; for shipping, the head. So an edit to a file that had already
//! changed is the same state, and asks nothing again, and a build folder
//! that was removed costs one ask more. The tree that has landed is told
//! by its own tree being `origin/main`'s, as a squash leaves it, and
//! `origin/main` is the one that the checkout last fetched: nothing here
//! reaches the network.
//!
//! An ask is a nudge, and holds nothing: the turn goes on once, and the
//! next stop ends it. Where git gives no answer, or the state cannot be
//! kept, nothing is asked.

use std::path::Path;

use crate::context::Context;
use crate::hook::event::Reply;
use crate::system::{Invocation, System};

/// The branch that a change lands on, and that nothing is asked of.
pub const MAIN: &str = "main";

/// What git leaves in its own folder while an operation is half done, by
/// the path that `git rev-parse --git-path` is asked for, with the
/// operation's name: a file, or a folder that holds something.
pub const IN_PROGRESS: [(&str, &str); 6] = [
    ("MERGE_HEAD", "merge"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
    ("REVERT_HEAD", "revert"),
    ("BISECT_LOG", "bisect"),
    ("rebase-merge", "rebase"),
    ("rebase-apply", "rebase"),
];

/// The file, under the hooks' folder of the build folder, that holds the
/// state that a commit was last asked for.
pub const COMMIT_ASKED: &str = "asked-commit";

/// The file, beside it, that holds the head that shipping was last asked
/// for.
pub const SHIP_ASKED: &str = "asked-ship";

/// What each ask says of the skill that holds the steps.
const SKILL: &str = "Open the skill `shipping`, `.agents/skills/shipping/SKILL.md`, and follow it";

/// Holds what git says of a checkout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standing {
    /// The branch that is checked out.
    pub branch: String,
    /// The operation of git that is half done, by its name; none when none
    /// is.
    pub operation: Option<&'static str>,
    /// The commit at the head.
    pub head: String,
    /// The paths that differ from the head, each with its two status
    /// letters, as `git status --porcelain` prints them; empty when the
    /// tree is clean.
    pub status: String,
    /// Whether the head's tree is `origin/main`'s.
    pub landed: bool,
    /// How many commits the head holds that `origin/main` does not.
    pub ahead: u64,
    /// How many of them no remote branch holds.
    pub unpushed: u64,
}

/// Names what a branch still owes before its change is on `main`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owed {
    /// Its tree holds paths that no commit holds.
    Commit {
        /// The branch.
        branch: String,
        /// The commit at its head.
        head: String,
        /// The paths that differ from the head, as [`Standing::status`]
        /// holds them.
        status: String,
    },
    /// Its tree is clean, and `origin/main` does not hold its commits.
    Ship {
        /// The branch.
        branch: String,
        /// The commit at its head.
        head: String,
        /// How many commits it holds that `origin/main` does not.
        ahead: u64,
        /// How many of them no remote branch holds.
        unpushed: u64,
    },
}

impl Owed {
    /// Returns the state that the ask is of: what is kept, so that the
    /// same state is asked about once.
    #[must_use]
    pub fn state(&self) -> String {
        match self {
            Self::Commit { head, status, .. } => format!("{head}\n{status}"),
            Self::Ship { head, .. } => head.clone(),
        }
    }

    /// Returns the name of the file that keeps the state asked about last.
    #[must_use]
    pub const fn kept(&self) -> &'static str {
        match self {
            Self::Commit { .. } => COMMIT_ASKED,
            Self::Ship { .. } => SHIP_ASKED,
        }
    }

    /// Returns what the agent is asked, in full sentences: what is the
    /// case, what to do, and when to do nothing and say so.
    #[must_use]
    pub fn says(&self) -> String {
        match self {
            Self::Commit { branch, status, .. } => format!(
                "`cargo xtask verify --fast` found nothing, and the branch `{branch}` holds {} path(s) that no commit holds. A finished change on a branch is yours to commit and to take to `main`, and you are asked to here. {SKILL} from its first step. Where the work is not finished, a path is left out on purpose, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each state of the tree.",
                status.lines().count()
            ),
            Self::Ship {
                branch,
                ahead,
                unpushed,
                ..
            } => format!(
                "`cargo xtask verify --fast` found nothing, and the branch `{branch}` holds {ahead} commit(s) that `origin/main` does not hold, {unpushed} of them on no remote branch. A change on a branch is done once it is on `main`, and you are asked to take it there. {SKILL} from the step that the branch stands at. Where the change has landed, you were asked to hold, or the checkout is not yours to ship, say so and end the turn. This is asked once for each commit."
            ),
        }
    }
}

/// Returns what the checkout still owes, or `None` where nothing is asked:
/// on `main`, with an operation half done, and on a branch that holds
/// nothing of its own or whose tree has landed.
#[must_use]
pub fn owed(standing: &Standing) -> Option<Owed> {
    if standing.branch == MAIN || standing.operation.is_some() {
        return None;
    }
    if !standing.status.is_empty() {
        return Some(Owed::Commit {
            branch: standing.branch.clone(),
            head: standing.head.clone(),
            status: standing.status.clone(),
        });
    }
    (standing.ahead > 0 && !standing.landed).then(|| Owed::Ship {
        branch: standing.branch.clone(),
        head: standing.head.clone(),
        ahead: standing.ahead,
        unpushed: standing.unpushed,
    })
}

/// Answers a stop at which `verify` found nothing: the ask that the
/// checkout of `context` owes, once for each state, or nothing.
#[must_use]
pub fn answer(context: &Context, system: &dyn System) -> Reply {
    let Some(owed) = read(system, &context.root).as_ref().and_then(owed) else {
        return Reply::Silent;
    };
    let kept = context.scratch("hook").join(owed.kept());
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

/// Reads what git says of the checkout at `root`; `None` on a head that is
/// on no branch, and where git gives no answer.
fn read(system: &dyn System, root: &Path) -> Option<Standing> {
    let branch = git(
        system,
        root,
        &["symbolic-ref", "--quiet", "--short", "HEAD"],
    )?;
    let branch = branch.trim().to_owned();
    if branch.is_empty() {
        return None;
    }
    let mut asked = vec!["rev-parse"];
    for (path, _) in IN_PROGRESS {
        asked.extend(["--git-path", path]);
    }
    let paths = git(system, root, &asked)?;
    let paths: Vec<&str> = paths.lines().collect();
    if paths.len() != IN_PROGRESS.len() {
        return None;
    }
    let operation = IN_PROGRESS
        .iter()
        .zip(&paths)
        .find(|(_, path)| {
            let left = root.join(path);
            system.read(&left).is_ok() || !system.list(&left).is_empty()
        })
        .map(|((_, name), _)| *name);
    let ids = git(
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
    let status = git(
        system,
        root,
        &["status", "--porcelain", "--untracked-files=all"],
    )?;
    let count = |args: &[&str]| -> Option<u64> { git(system, root, args)?.trim().parse().ok() };
    Some(Standing {
        branch,
        operation,
        head: (*head).to_owned(),
        status,
        landed: tree == main,
        ahead: count(&["rev-list", "--count", "origin/main..HEAD"])?,
        unpushed: count(&["rev-list", "--count", "HEAD", "--not", "--remotes"])?,
    })
}

/// What a git command printed in `root`, when it ran and succeeded.
fn git(system: &dyn System, root: &Path, args: &[&str]) -> Option<String> {
    let output = system.run(&Invocation::new("git", args, root)).ok()?;
    output.succeeded().then_some(output.stdout)
}

#[cfg(test)]
mod tests;
