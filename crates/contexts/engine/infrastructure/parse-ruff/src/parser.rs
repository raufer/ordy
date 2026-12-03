// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor as the engine asks for a parser: the trait of `ports`,
//! held by a value that keeps nothing.

use facts::{Extractor, Facts};
use ports::Parser;

use crate::extract::{EXTRACTOR, STACK, extract};

/// Ruff's parser, as the engine asks for a parser: what [`extract`] gives
/// for a file's bytes, under the trait of `ports`.
///
/// It keeps nothing from one file to the next, so every value of it reads
/// the same bytes into the same facts, and each file's facts state the
/// extractor of this crate.
///
/// # Examples
///
/// ```
/// use ordy_parse_ruff::{EXTRACTOR, Ruff};
/// use ports::Parser;
///
/// let facts = Ruff.facts(b"import os\n");
///
/// assert!(facts.whole(EXTRACTOR));
/// assert_eq!(facts.imports.len(), 1);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Ruff;

impl Parser for Ruff {
    fn facts(&self, bytes: &[u8]) -> Facts {
        extract(bytes)
    }

    fn extractor(&self) -> Extractor {
        EXTRACTOR
    }

    fn stack(&self) -> usize {
        STACK
    }
}
