// SPDX-License-Identifier: MIT OR Apache-2.0
//! The runners that every job of every workflow runs on: one list of the
//! labels of GitHub's hosted runners, which the holder of credentials holds
//! the release and the benchmark to, and a test that holds every job of
//! every workflow to it (`labels.rs`); and each other way of naming a
//! runner, planted in a copy of a committed workflow (`planted.rs`).

mod labels;
mod planted;

pub(super) use labels::{RUNNERS, committed, off_the_list};
