// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each build backend's keys state of a project's roots (1.23 to 1.31 of `docs/spec/graph.md`).
//!
//! Every key that a backend reads, and every folder that it names, is
//! judged before any folder is stated: an invalid file is never
//! read as one that states a folder, or as one of a form not read.
//! `backend.rs` reads which backend a file names and hands the file to that
//! backend's reading: `setuptools.rs`, `hatchling.rs`, `flit.rs` and
//! `poetry.rs` hold one each, and `folders.rs` the reading of a backend
//! whose one key names one folder. `keys.rs` reads the value at a key, and
//! `folders.rs` the folder that a text names from the project's.

mod backend;
mod flit;
mod folders;
mod hatchling;
mod keys;
mod poetry;
mod setuptools;

pub(crate) use backend::stated;
