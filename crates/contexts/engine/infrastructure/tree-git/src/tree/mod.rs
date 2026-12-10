// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository and its working tree.
//!
//! `repository.rs` opens a repository, `configuration.rs` judges its own
//! configuration before the library reads it, `refused.rs` says why a
//! folder was not opened, `handle.rs` holds the tree's type, `index.rs`
//! judges and reads the index, `working.rs` reads the
//! working tree from the index and the disk and says which rule ignores a
//! path, `disk.rs` finds a path on
//! disk by the names that its folders list and through no link, and keeps
//! what they list between runs, `walk.rs`
//! walks the untracked paths through those names, `nested.rs` tells a
//! folder that holds a repository of its own, `rules.rs` holds the
//! exclude rules that the walk asks, `place.rs` says where the way to a file
//! that the rules come from ends, `fold.rs` says which
//! spellings of a name are one, and `failure.rs` says a failure in the
//! trait's words.

mod configuration;
mod disk;
mod failure;
mod fold;
mod handle;
mod index;
mod nested;
mod place;
mod refused;
mod repository;
mod rules;
mod walk;
mod working;

#[cfg(test)]
mod tests;

pub(crate) use failure::in_no_words_of_a_file;
pub use handle::GitTree;
pub use repository::{Repositories, Repository};
pub(crate) use rules::{AS_GIT, MOST, named};
pub(crate) use working::TARGET;
