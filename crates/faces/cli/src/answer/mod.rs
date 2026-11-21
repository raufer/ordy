// SPDX-License-Identifier: MIT OR Apache-2.0
//! The answer to a command line: the program's tree, the form that the caller asked for, and the output with the text to write and the status to exit with.

mod form;
mod leaves;
mod run;

#[cfg(test)]
mod tests;

pub use form::{Form, OUTPUT};
pub use leaves::tree;
pub use run::{Answered, Stream, answer};
