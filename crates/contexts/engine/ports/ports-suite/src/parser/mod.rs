// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a parser must do: `checks.rs` holds the check,
//! and `planted.rs` the parser that lies, which the check's own tests
//! hold it to.

mod checks;

#[cfg(test)]
mod planted;
#[cfg(test)]
mod tests;

pub use checks::assert_reads_by_content;
