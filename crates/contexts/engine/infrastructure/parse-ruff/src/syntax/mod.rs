// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's syntax under the grammar of a version of Python: `python.rs` names
//! the version, `answer.rs` holds what reading found, and `read.rs` reads.

mod answer;
mod python;
mod read;

#[cfg(test)]
mod tests;

pub use answer::{Kind, Syntax, SyntaxError};
pub use python::Python;
pub use read::read;
