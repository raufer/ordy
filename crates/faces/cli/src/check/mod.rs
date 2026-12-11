// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check`: it checks a change in the native reading, the default rules held on the graphs of its head and its base, or import-linter's contracts in the compatible reading, and exits as section 5 of `docs/spec/check.md` says.

pub(crate) mod args;
mod leaf;
pub(crate) mod run;

#[cfg(test)]
mod tests;

pub use leaf::command;
