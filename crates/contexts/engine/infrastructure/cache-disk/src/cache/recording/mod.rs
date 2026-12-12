// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording of a run laid out as bytes, for a run to keep under a key of its own, and read back: `laid.rs` writes and reads it.

mod laid;

#[cfg(test)]
mod tests;

pub(super) use laid::{from_laid, laid};
