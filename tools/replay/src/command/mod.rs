// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command: what the comparer reads from its command line and its files, and what it prints and exits with.
//!
//! [`args`] holds the command line, [`report`] what is printed, and [`run()`]
//! the command, which `main` calls with the one function that reads a file.

pub mod args;
pub mod report;
pub mod run;

#[cfg(test)]
mod tests;

pub use run::{Ran, run};
