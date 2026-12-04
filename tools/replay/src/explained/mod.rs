// SPDX-License-Identifier: MIT OR Apache-2.0
//! The explanations: what a person says of each thing that the engine finds beyond the oracle.

mod fields;
mod read;

#[cfg(test)]
mod tests;

pub(crate) use fields::repeated;
pub use read::{Explanation, read};
