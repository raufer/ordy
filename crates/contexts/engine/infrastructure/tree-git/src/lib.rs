// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's trees: the tree of files at a revision, read from git's objects with no checkout, the working tree, and what changed between two of them.
//!
//! An adapter of the engine's `infrastructure`, and the one crate that
//! depends on the git library. It holds the working tree today: a
//! [`Repository`] is opened by its folder, and gives its working tree, the
//! files as they stand on disk, as a [`GitTree`]; [`Repositories`] gives
//! the working tree at a folder that a caller names, as the engine asks
//! for one; the tree at a revision and what changed between two revisions
//! arrive beside it. Nothing of the library's own types leaves the crate,
//! and no program is started: the repository's own files are read, and no
//! file of a user's, neither an exclude file nor a configuration, so that
//! one repository gives one working tree whoever asks.

mod tree;

pub use tree::{GitTree, Repositories, Repository};
