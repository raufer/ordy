// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a parser: what stands for one in tests.

use std::collections::BTreeMap;

use facts::{ContentId, Facts, ParseStatus};

use super::port::Parser;

/// Holds, in memory, what each file says: the facts that a test gave for
/// its bytes.
///
/// The parser is made from the facts of a file that says nothing, which
/// state its extractor, and gives them for any bytes that the test gave
/// nothing for. Whatever it gives, it gives under the content id of the
/// bytes asked and under its own extractor, as a parser does. Whether a
/// file is UTF-8 is read from its bytes, whatever was given: bytes that
/// are not say nothing, and are read as not UTF-8 from their first such
/// byte; and facts given as not UTF-8 for bytes that are, are read as
/// valid. So the form gives no facts that no parser could give for the
/// bytes' encoding. Whether the grammar admits a file is the test's to
/// give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryParser {
    /// The facts of a file that says nothing, which state the extractor.
    blank: Facts,
    /// The facts given for each file, by the content id of its bytes.
    given: BTreeMap<ContentId, Facts>,
}

impl MemoryParser {
    /// Returns a parser that reads every file as `blank` says, under the
    /// extractor that `blank` states.
    #[must_use]
    pub const fn new(blank: Facts) -> Self {
        Self {
            blank,
            given: BTreeMap::new(),
        }
    }

    /// Returns the parser with `facts` as what the file of `bytes` says.
    /// Their header is given the content id of `bytes` and the parser's
    /// extractor, whatever it stated, and whether the file is UTF-8 is
    /// read from the bytes.
    #[must_use]
    pub fn with(mut self, bytes: &[u8], facts: Facts) -> Self {
        self.given.insert(ContentId::of(bytes), facts);
        self
    }
}

impl Parser for MemoryParser {
    fn facts(&self, bytes: &[u8]) -> Facts {
        let content = ContentId::of(bytes);
        let mut facts = self.given.get(&content).unwrap_or(&self.blank).clone();
        facts.header.content = content;
        facts.header.extractor = self.blank.header.extractor;
        match std::str::from_utf8(bytes) {
            Err(error) => {
                let offset = u64::try_from(error.valid_up_to()).unwrap_or(u64::MAX);
                facts.header.parse = ParseStatus::NotUtf8 { offset };
                facts.header.caps.clear();
                facts.definitions.clear();
                facts.imports.clear();
                facts.lazy_modules.clear();
                facts.all.clear();
            }
            Ok(_) => {
                if matches!(facts.header.parse, ParseStatus::NotUtf8 { .. }) {
                    facts.header.parse = ParseStatus::Valid;
                }
            }
        }
        facts
    }
}
