// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every adapter of a parser must do: `checks.rs` holds the check.

mod checks;

#[cfg(test)]
mod tests;

pub use checks::assert_reads_by_content;
