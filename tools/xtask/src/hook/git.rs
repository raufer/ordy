// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the hooks ask of git: what one command printed, and the branch
//! that is checked out.
//!
//! The branch is asked for by its full name, `refs/heads/<branch>`, and
//! told from that name alone. The short name that git prints for a head is
//! no branch's name where another ref shares it: beside a tag `main`, the
//! branch `main` is printed as `heads/main`, and a reader of the short name
//! would not know `main` when it saw it.

use std::path::Path;

use crate::system::{Invocation, System};

/// What the full name of a branch opens with.
pub(super) const HEADS: &str = "refs/heads/";

/// The branch that a change lands on, as [`branch`] names it.
pub(super) const MAIN: &str = "main";

/// Returns what a git command printed in `folder`; `None` where git could
/// not start, and where it failed, whatever it printed.
pub(super) fn printed(system: &dyn System, folder: &Path, args: &[&str]) -> Option<String> {
    let output = system.run(&Invocation::new("git", args, folder)).ok()?;
    output.succeeded().then_some(output.stdout)
}

/// Returns the branch that is checked out in `folder`, as what follows
/// [`HEADS`] in its full name; `None` where the head is on no branch, and
/// where git gives no answer.
pub(super) fn branch(system: &dyn System, folder: &Path) -> Option<String> {
    let full = printed(system, folder, &["symbolic-ref", "--quiet", "HEAD"])?;
    full.trim()
        .strip_prefix(HEADS)
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}
