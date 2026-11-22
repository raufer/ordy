// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of syntax on the fake machine, asked directly: what it writes
//! and starts for texts of both languages, what it answers for each text,
//! and what a failure says. The parts that read through it hold the rest:
//! `known/reader.rs` and `known/copies.rs` the batches, the failures of git
//! and of a copy, and `upstream/stage.rs` a text that is never given.

mod asked;
mod run;

pub(crate) use asked::{read_at, test_at};
