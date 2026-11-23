// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parser's one way in: a file's syntax read into facts.
//!
//! [`extract`] reads one file's bytes with Ruff's parser, under the grammar
//! of Python 3.15, and returns what the file says in the types of the crate
//! `facts`: its parse status, each definition, each import with the bodies
//! and the guards that its statement stands in, and each statement that
//! changes `__all__` or `__lazy_modules__`. [`EXTRACTOR`] is the version
//! that the facts state, and [`DEPTH`] the nesting that the reading stops
//! at. The crate owns no word of its own: it translates a syntax tree, and
//! nothing of the parser's own types leaves it.

mod extract;
mod syntax;
mod text;
mod walk;

pub use extract::{EXTRACTOR, extract};
pub use syntax::DEPTH;
