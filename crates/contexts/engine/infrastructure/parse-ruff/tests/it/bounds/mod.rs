// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bounds of a reading: `limits.rs` holds the bound on nesting at its
//! edge, in each way of nesting; `shapes.rs` the texts that are not well
//! formed, which no count of tokens follows; and `cost.rs` the time that a
//! reading takes, which grows with the file and never with its square.

mod cost;
mod limits;
mod shapes;
