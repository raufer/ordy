// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering for a person: the output's own fields, laid out to be read, and nothing that the line lacks.
//!
//! `render.rs` lays out every output as its fields, and `profile.rs` a
//! profile as the few lines that a person reads.

mod profile;
mod render;

#[cfg(test)]
mod tests;

pub use render::render;
