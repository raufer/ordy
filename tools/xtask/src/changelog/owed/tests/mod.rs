// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change owes the changelog: in `files.rs`, which files of
//! `changes/` it brings and removes; in `findings.rs`, a finding for each
//! thing that the tree's rows owe and none of them answers; in
//! `removed.rs`, the findings of a row or a file that the change removes.

mod files;
mod findings;
mod given;
mod removed;
