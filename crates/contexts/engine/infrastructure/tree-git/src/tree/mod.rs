// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository and its working tree.
//!
//! `repository.rs` opens a repository, `refused.rs` says why a folder was
//! not opened, `user.rs` says whose exclude file a working tree honours,
//! `handle.rs` holds the tree's type, `working.rs` reads the working tree
//! from the index and the disk, `disk.rs` finds a path on disk by the
//! names that its folders list and through no link, `walk.rs` walks the
//! untracked paths through those names, `rules.rs` holds the exclude
//! rules that the walk asks, `fold.rs` says which spellings of a name are
//! one, and `failure.rs` says a failure in the trait's words.

mod disk;
mod failure;
mod fold;
mod handle;
mod refused;
mod repository;
mod rules;
mod user;
mod walk;
mod working;

#[cfg(test)]
mod tests;

pub use handle::GitTree;
pub use repository::{Repositories, Repository};
pub use user::User;
