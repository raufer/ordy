// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file of records, the engine's answers, read into the comparer's one form, each name of a fingerprint read as the module that it names.

mod module;
mod read;

#[cfg(test)]
mod tests;

pub use module::{is_file, module, refused};
pub use read::read;
