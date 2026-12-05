// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check`: it checks import-linter's contracts of a folder in the compatible reading, and exits as import-linter exits.

mod args;
mod leaf;
mod run;

#[cfg(test)]
mod tests;

pub use leaf::command;
