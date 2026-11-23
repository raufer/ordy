// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every reader of a project's file must do: `checks.rs` holds the check.

mod checks;

#[cfg(test)]
mod tests;

pub use checks::assert_reads_by_content;
