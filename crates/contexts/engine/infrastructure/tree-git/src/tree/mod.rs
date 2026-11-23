// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository and its working tree.
//!
//! `repository.rs` opens a repository, `user.rs` says whose exclude file a
//! working tree honours, `handle.rs` holds the tree's type, `working.rs`
//! reads the working tree from the index and the disk, `disk.rs` finds a
//! path on disk by its exact names and through no link, and `failure.rs`
//! says a failure in the trait's words.

mod disk;
mod failure;
mod handle;
mod repository;
mod user;
mod working;

pub use handle::GitTree;
pub use repository::{Repositories, Repository};
pub use user::User;
