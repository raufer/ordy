// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a change touches (2.1 of `docs/spec/impact.md`).

use std::collections::BTreeSet;

use ports::Tree;

use crate::build::Said;
use crate::resolve::edited;

/// Returns the path of each file that one of two codebases holds and the
/// other lacks, or that the two hold with other bytes once each CRLF is read
/// as LF: the head's, `tree` and what `said` says of it, and the base's,
/// `base` and what `was` says. Each file was read when its graph was built,
/// or for the key of a graph kept, so a file whose content id is the same on
/// both is read no more. Every file of a codebase has one, since a graph is
/// kept only with the content id of each file that it read.
pub(crate) fn touched<H: Tree, B: Tree>(
    (tree, said): (&H, &Said),
    (base, was): (&B, &Said),
) -> BTreeSet<String> {
    let (ours, theirs) = (said.files(), was.files());
    let paths: BTreeSet<&str> = ours.keys().chain(theirs.keys()).copied().collect();
    paths
        .into_iter()
        .filter(|path| match (ours.get(path), theirs.get(path)) {
            (Some(of), Some(then)) => {
                let same = said.contents.get(*of) == was.contents.get(*then);
                !same && edited((tree, of), (base, then))
            }
            (None, _) | (_, None) => true,
        })
        .map(str::to_owned)
        .collect()
}
