// SPDX-License-Identifier: MIT OR Apache-2.0
//! What changed between two trees of one repository, each move found as git's rename detection finds it.
//!
//! A move is one that `git diff --find-renames --no-rename-empty` finds,
//! by git's own rule, with no copy, no empty file, no link and no nested
//! tree: a revision's tree against another's or against the working tree,
//! whole where the bytes are the same and a guess otherwise. The moves
//! alone read no token of a path that both trees hold, so a working tree
//! hashes only the files that a change added.
//!
//! `renames.rs` tells what changed, or the moves alone, and pairs the
//! files that left the base's paths with those that reached the head's: the same bytes first,
//! then a file of the same name alike, then the files most alike, with
//! git's defaults, no copy and no empty file; `spans.rs` measures how
//! much of one file's bytes another holds, as git measures it.

mod renames;
mod spans;

pub(crate) use renames::{between, moved};
