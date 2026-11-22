// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parser's one way in: a file's syntax read into facts.
//!
//! It reads one file's bytes under the grammar of a version of Python, with
//! Ruff's parser, and says whether that grammar admits the file, and where it
//! does not ([`read`]). Nothing of the parser's own types leaves the crate:
//! a caller meets [`Syntax`], [`SyntaxError`], [`Kind`] and [`Python`] alone.

mod syntax;

pub use syntax::{Kind, Python, Syntax, SyntaxError, read};
