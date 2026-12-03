// SPDX-License-Identifier: MIT OR Apache-2.0
//! The selector through the crate's public surface: `reading.rs` holds a selector read, written and refused to the reference model's, and `asked.rs` the set that it names on a graph; `measure.rs`, run by hand and ignored otherwise, prints the times of a selector asked of a snapshot, and judges nothing.

mod asked;
mod measure;
mod reading;
