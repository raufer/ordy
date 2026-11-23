// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a command line: whether its words are text, which leaf they name, which options they give, and how much of the caller's text an output carries.

mod bound;
mod read;
mod text;

#[cfg(test)]
mod tests;

pub use bound::ECHO;
pub(crate) use bound::echo;
pub(crate) use read::{Asks, Line, Read, named_path, read};
pub(crate) use text::{texts, written};
