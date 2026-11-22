// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file of records, the engine's answers, read into the comparer's one form.

mod read;

#[cfg(test)]
mod tests;

pub use read::read;
