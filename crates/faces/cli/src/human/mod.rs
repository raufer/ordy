// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rendering for a person: the output's own fields, laid out to be read, and nothing that the line lacks.

mod render;

#[cfg(test)]
mod tests;

pub use render::render;
