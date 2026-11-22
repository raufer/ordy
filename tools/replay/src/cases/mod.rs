// SPDX-License-Identifier: MIT OR Apache-2.0
//! The specification's cases: a case of `docs/spec/cases/` read into its two layers, and the words of a command line as JSON.
//!
//! A case is a Markdown file. Its **first layer** is the one fenced block
//! whose info string is `toml layer-1`: a graph and its rules, with the
//! verdicts and breaches expected, which the integration tests of this tool
//! judge on the reference model. Its **second layer** is the one block of
//! `toml layer-2`: a tree, the command lines a person or an agent types in
//! it, the words each hands to the program, and the answers expected, with
//! the sections of the pages that the answers wait for, which the sketches
//! of the case's prose cite, as [`sketches()`] reads them; a case holds no
//! raw HTML, which [`raw_html`] finds. [`read()`] finds
//! the two blocks, as a
//! parser of Markdown reads them (`pulldown-cmark`, with no extension), and
//! [`json`] writes a command line's words as the stand-in program `words`
//! prints them, so that the tests can hold what bash and zsh hand over.

mod html;
mod read;
mod sketches;
mod words;

#[cfg(test)]
mod tests;

pub use html::raw_html;
pub use read::{Block, Case, Layer, Unread, read};
pub use sketches::{Sketch, Sketched, sketches};
pub use words::json;
