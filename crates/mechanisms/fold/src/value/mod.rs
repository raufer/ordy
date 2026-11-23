// SPDX-License-Identifier: MIT OR Apache-2.0
//! A value: what it holds, the width that it is kept within, how it is made and read, and its order.
//!
//! `width.rs` holds the width; `kept.rs` the value and its shapes; `make.rs`
//! how a value is made within a width; `order.rs` what a value admits and
//! the order of approximation; `ends.rs` the start and the end that texts
//! share, counted in characters.

mod ends;
mod kept;
mod make;
mod order;
mod width;

#[cfg(test)]
mod tests;

pub(crate) use ends::{first, last, length, mirrored, shared_end, shared_start, skip};
pub(crate) use kept::Held;
pub use kept::{Shape, Value};
pub use width::Width;
