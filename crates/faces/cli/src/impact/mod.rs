// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `impact`: which tests a change can reach, with why, as `docs/spec/impact.md` states it.

mod leaf;
mod run;

#[cfg(test)]
mod tests;

pub use leaf::command;
