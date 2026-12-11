// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording as a stage asks it: what one recorded run of the suite was seen to use, at one revision, asked by path.
//!
//! `recorded.rs` holds what a recording speaks in, and `asked.rs` the
//! recording itself: its paths stand in one text, one after another in
//! their order, and its uses' places in one list, so that a recording of
//! many paths is a few runs of bytes; `laid.rs` writes it as such, for a
//! run to keep, and reads it back with a copy of each run and nothing
//! parsed.

mod asked;
mod laid;
mod recorded;

pub use asked::Recording;
pub use recorded::{Actor, Ran, Recorded, Use, Used};
