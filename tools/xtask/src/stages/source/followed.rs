// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every file that a crate's source reads is named by a path that the
//! reader follows: a read that it cannot follow is the stage's own finding,
//! `[source]`, at its line.
//!
//! A change runs the tests of each crate whose source reads a file that it
//! holds ([`crate::affected`]), and which files a crate reads is read from
//! its source, in the forms that [`crate::affected::follow`] states. A path
//! that is built in another form names a file that the reader cannot know:
//! a change to that file would run no test of the crate. So the read is
//! taken for the whole repository, which is the safe side and costs every
//! change the crate's tests; and it is refused here, so that the tree holds
//! none and the safe side is never what a run rests on.
//!
//! The finding says which of four things is so ([`Unfollowed`]): the
//! crate's folder taken where no followed form consumes it, an including
//! macro given what is no literal, a doc test that reads, or a path that
//! leads out of the repository.
//!
//! The reads are those that the run has read with its change
//! ([`crate::context::Context::measure`]). Each is of a crate that the
//! stage judges, since a read that is followed nowhere makes every change
//! affect its crate. A read that is followed to a file or to a folder is
//! none, the
//! repository's top among the folders: [`crate::affected::reads::said`]
//! says that one in the note of the tests' stage.

use crate::affected::follow::Unfollowed;
use crate::affected::reads::Reads;
use crate::context::Context;
use crate::finding::Finding;

/// What a finding of this judgment is reported as: the stage's own name.
const STAGE: &str = "source";

/// Returns a finding for each read that the reader follows nowhere, at the
/// line that names it, in the order of the reads, which hold each place
/// once for each reason.
#[must_use]
pub fn findings(context: &Context) -> Vec<Finding> {
    let Reads::Known(reads) = &context.reads else {
        return Vec::new();
    };
    reads
        .iter()
        .filter_map(|read| {
            let (message, fix) = said(read.unfollowed?);
            Some(Finding::new(STAGE, &read.at.0, read.at.1, message, fix))
        })
        .collect()
}

/// What the finding says of a read that is followed nowhere for the reason
/// `why`, and what to do: each true of that reason, since the finding is
/// listed nowhere and is mended.
const fn said(why: Unfollowed) -> (&'static str, &'static str) {
    match why {
        Unfollowed::Folder => (
            "The crate's folder is taken here in a form that the reader of what a crate reads cannot follow to what is read, so a change to a file that is read through it would run no test of this crate.",
            "Write the path where the folder is taken, by `join` with literals, in a statement of its own that `let` binds, outside any other macro's arguments: `let path = Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"…\");`. Or embed the file with `include_str!`.",
        ),
        Unfollowed::Included => (
            "The macro brings in a file whose path is given here in a form that the reader of what a crate reads cannot follow, so a change to that file would run no test of this crate.",
            "Give the macro one string literal, or `concat!(env!(\"CARGO_MANIFEST_DIR\"), \"…\")` with literals alone after the folder.",
        ),
        Unfollowed::DocTest => (
            "This doc test reads a file or takes the crate's folder, and the reader of what a crate reads follows no path in a doc test, so a change to what it reads would run no test of this crate.",
            "Read the file in a test of the crate, and write in the example what it shows.",
        ),
        Unfollowed::Unresolved => (
            "The path that is read here leads out of the repository, or cannot be resolved inside it, so a change to the file that it reads would run no test of this crate.",
            "Read a file of the repository, by a path that leads to it through no link out of the repository.",
        ),
    }
}
