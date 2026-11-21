// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a command line: which leaf its words name, which options it gives, and how much of the caller's text an output carries.

mod bound;
mod read;

#[cfg(test)]
mod tests;

pub use bound::ECHO;
pub(crate) use bound::echo;
pub(crate) use read::{Asks, Line, Read, read};
