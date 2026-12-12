// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every reader of recordings must do: `checks.rs` holds the check.

mod checks;

#[cfg(test)]
mod tests;

pub use checks::assert_reads_each_file_as_it_stands;
