// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a parser: what stands for one in tests.

use std::collections::BTreeMap;

use facts::{ContentId, Extractor, Facts, ParseStatus};

use super::declared::declared_encoding;
use super::port::Parser;

/// Holds, in memory, what each file says: the facts that a test gave for
/// its bytes.
///
/// The parser is made from the facts of a file that says nothing, which
/// state its extractor, and gives them for any bytes that the test gave
/// nothing for. Whatever it gives, it gives under the content id of the
/// bytes asked and under its own extractor, as a parser does.
///
/// Whether a file is UTF-8 is read from its bytes, whatever was given:
/// bytes that are not are read as not UTF-8 from their first such byte,
/// and facts given as not UTF-8 for bytes that are, are read as valid.
/// Facts given as encoded are read as encoded only where the bytes declare
/// that encoding ([`declared_encoding`]), and then whatever the bytes are,
/// as a parser reads a file's declaration before it tries its bytes; where
/// the bytes declare no such encoding, the file is read by its bytes, as
/// not UTF-8 or as valid. So the form gives no answer on a file's encoding
/// that the suite of a parser refuses. A file that is read as not UTF-8 or
/// as encoded says nothing: whatever else the facts given for it hold is
/// left out, so that its facts hold together. Whatever a file whose text
/// is read is given to say is given as it is. Whether the grammar admits
/// a file, and whether a file that declares an encoding is read as
/// encoded, are the test's to give.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoryParser {
    /// The facts of a file that says nothing, which state the extractor.
    blank: Facts,
    /// The facts given for each file, by the content id of its bytes.
    given: BTreeMap<ContentId, Facts>,
    /// The bytes of stack that it states its reading takes.
    stack: usize,
}

/// The bytes of stack that the in-memory parser states, until a test gives
/// another: 2 MiB, what the system gives a thread that asks for none.
const MEMORY_STACK: usize = 2 << 20;

impl MemoryParser {
    /// Returns a parser that reads every file as `blank` says, under the
    /// extractor that `blank` states.
    #[must_use]
    pub const fn new(blank: Facts) -> Self {
        Self {
            blank,
            given: BTreeMap::new(),
            stack: MEMORY_STACK,
        }
    }

    /// Returns the parser stating that its reading takes `stack` bytes of
    /// stack.
    #[must_use]
    pub const fn with_stack(mut self, stack: usize) -> Self {
        self.stack = stack;
        self
    }

    /// Returns the parser with `facts` as what the file of `bytes` says.
    /// Their header is given the content id of `bytes` and the parser's
    /// extractor, whatever it stated; whether the file is UTF-8 is read
    /// from the bytes; and facts of a file whose text is not read say
    /// nothing.
    #[must_use]
    pub fn with(mut self, bytes: &[u8], facts: Facts) -> Self {
        self.given.insert(ContentId::of(bytes), facts);
        self
    }
}

impl Parser for MemoryParser {
    fn extractor(&self) -> Extractor {
        self.blank.header.extractor
    }
    fn stack(&self) -> usize {
        self.stack
    }

    fn facts(&self, bytes: &[u8]) -> Facts {
        let content = ContentId::of(bytes);
        let mut facts = self.given.get(&content).unwrap_or(&self.blank).clone();
        facts.header.content = content;
        facts.header.extractor = self.blank.header.extractor;
        let (encoded, given_as_unread) = match &facts.header.parse {
            ParseStatus::Encoded { encoding } => {
                (declared_encoding(bytes) == Some(encoding.as_str()), true)
            }
            ParseStatus::NotUtf8 { .. } => (false, true),
            ParseStatus::Valid | ParseStatus::Invalid(_) => (false, false),
        };
        // A file that is not read as encoded is read by its bytes: what
        // was given of its encoding stands only where the bytes agree.
        if !encoded {
            if let Err(error) = std::str::from_utf8(bytes) {
                let offset = u64::try_from(error.valid_up_to()).unwrap_or(u64::MAX);
                facts.header.parse = ParseStatus::NotUtf8 { offset };
            } else if given_as_unread {
                facts.header.parse = ParseStatus::Valid;
            }
        }
        let read = match facts.header.parse {
            ParseStatus::NotUtf8 { .. } | ParseStatus::Encoded { .. } => false,
            ParseStatus::Valid | ParseStatus::Invalid(_) => true,
        };
        if !read {
            facts.header.caps.clear();
            facts.enclosures.clear();
            facts.definitions.clear();
            facts.imports.clear();
            facts.lazy_modules.clear();
            facts.all.clear();
        }
        facts
    }
}
