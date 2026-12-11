// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering for a person: the output's own fields, laid out to be read, and nothing that the line lacks.
//!
//! `render.rs` lays out every output as its fields, `profile.rs` a
//! profile as the few lines that a person reads, `question.rs` the
//! answer of a question likewise, `check.rs` a check in the native
//! reading as a few lines, `impact.rs` the tests that a change can reach
//! likewise, and `compatible.rs` a check as import-linter
//! reports it.

mod check;
mod compatible;
mod impact;
mod profile;
mod question;
mod render;

#[cfg(test)]
mod tests;

pub use render::render;
