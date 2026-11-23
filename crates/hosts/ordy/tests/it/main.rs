// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program as a caller meets it: its two streams and its exit status, in `process.rs`; and, in `profile.rs` and `projects.rs`, what it answers of a repository's working tree that `git` made, which the tests make on Unix.

mod process;
#[cfg(unix)]
mod profile;
#[cfg(unix)]
mod projects;
