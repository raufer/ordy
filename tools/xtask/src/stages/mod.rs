// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stages that `verify` runs over this repository, and what they share:
//! starting a tool, and telling a tool's findings from its failure.
//!
//! Each stage reads its tool's own report into findings. A tool that exits
//! non-zero and reports nothing that reads as a finding has failed.

pub mod cargo_lints;
pub mod cargo_messages;
pub mod clippy;
pub mod dependencies;
pub mod doc;
pub mod doctest;
pub mod format;
pub mod graph;
pub mod guides;
pub mod nextest;
mod prose;
pub mod python;
pub mod reuse;
pub mod source;
mod standard;
mod tool;

#[cfg(test)]
mod tests;

pub use prose::{at_file, joined, quoted};
pub use standard::standard;
pub use tool::{CARGO_INSTALL, Tool, cargo, cargo_for, no_crate, rust_decision};
