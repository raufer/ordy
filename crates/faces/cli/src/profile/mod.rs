// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `profile`: what the graph of a folder's files holds, asked of an engine.

mod args;
mod leaf;
mod run;

#[cfg(test)]
mod tests;

pub use leaf::command;
