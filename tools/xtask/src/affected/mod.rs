// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change affects in the Rust workspace: which crates, and so which tests.
//!
//! A changed file affects the crate that holds it, and each crate whose
//! source reads it from outside its own folder ([`crates`], [`reads`]): a
//! file that a crate reads is that crate's, as much as its own. A change to
//! a file of a crate affects every test of the crate: its unit tests, its
//! integration test binaries and its doc tests. No part of a crate's tests
//! is chosen by the changed file's name: a test under `tests/`, or in a
//! `tests.rs` that a folder's files share, reads source that its name does
//! not say.
//!
//! A file that the workspace's build reads affects every crate, as does a
//! changed set that cannot be read, and a change whose readers were not
//! read or cannot be: a context reads the two together
//! ([`crate::context::Context::measure`]). A file that belongs to no crate, that no crate's source reads and
//! that the build does not read affects none. A crate that depends on an
//! affected one is not affected: `crate::stages::standard` says whose it is.
//!
//! Which files a crate's source reads is read from the source itself
//! ([`follow`]): a path is followed as far as its literals go, in the forms
//! stated there, and a folder that a crate reads is every file under it. A
//! read that no form follows is taken for the repository's top, and the
//! stage `source` refuses it where it stands.

mod chain;
pub mod crates;
pub mod follow;
mod given;
pub mod reads;
#[cfg(test)]
mod tests;

pub use crates::{NEXTEST_CONFIG, Scope, WORKSPACE_FILES, packages, scope};
