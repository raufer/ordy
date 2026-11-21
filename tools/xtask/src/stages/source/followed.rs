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
//! The reads are those that the run has read with its change
//! ([`crate::context::Context::measure`]). Each is of a crate that the
//! stage judges, since a read that is followed nowhere makes every change
//! affect its crate. A read that is followed to a file or to a folder is
//! none, the
//! repository's top among the folders: [`crate::affected::reads::said`]
//! says that one in the note of the tests' stage.

use crate::affected::reads::Reads;
use crate::context::Context;
use crate::finding::Finding;

/// What a finding of this judgment is reported as: the stage's own name.
const STAGE: &str = "source";

/// Returns a finding for each read that the reader follows nowhere, at the
/// line that names it, in the order of the files and their lines, each
/// place once.
#[must_use]
pub fn findings(context: &Context) -> Vec<Finding> {
    let Reads::Known(reads) = &context.reads else {
        return Vec::new();
    };
    let mut places: Vec<&(String, u32)> = reads
        .iter()
        .filter(|read| !read.followed)
        .map(|read| &read.at)
        .collect();
    places.sort();
    places.dedup();
    places
        .into_iter()
        .map(|(file, line)| {
            Finding::new(
                STAGE,
                file,
                *line,
                "The path of a file that the crate reads is built here in a form that the reader of what a crate reads cannot follow, so a change to that file would run no test of this crate.",
                "Write the path so that its literals lead from the crate's folder to the file or the folder that is read, as `Path::new(env!(\"CARGO_MANIFEST_DIR\")).join(\"…\")`, or embed the file with `include_str!`.",
            )
        })
        .collect()
}
