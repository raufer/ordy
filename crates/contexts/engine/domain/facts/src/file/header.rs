// SPDX-License-Identifier: MIT OR Apache-2.0
//! The facts' header: what read the file, which bytes it read, whether the
//! grammar admits them, and where the extractor stopped.

use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use super::content::ContentId;

/// Holds the facts' first part: the extractor that read the file, the
/// content id of its bytes, its parse status and each cap that the
/// extractor hit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Header {
    /// The extractor that read the file's bytes into these facts.
    pub extractor: Extractor,
    /// The content id of those bytes.
    pub content: ContentId,
    /// Whether the grammar admits the file.
    pub parse: ParseStatus,
    /// Each cap that the extractor hit, in the order of the file.
    pub caps: Vec<Cap>,
}

/// Names the extractor that read a file into its facts, by the version that
/// it states: a version raised by every change to what it reads, its
/// parser's pin and the grammar it reads under among them, so that facts of
/// another version are another extractor's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Extractor(u32);

impl Extractor {
    /// Returns the extractor of version `number`.
    #[must_use]
    pub const fn new(number: u32) -> Self {
        Self(number)
    }

    /// Returns the version that the extractor states.
    #[must_use]
    pub const fn number(self) -> u32 {
        self.0
    }
}

/// Names what reading a file's syntax found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParseStatus {
    /// The grammar admits every statement of the text that was read: the
    /// whole file's where the header holds no cap, and the text outside the
    /// statement of each cap where it holds some. `Facts::whole` answers
    /// both at once.
    Valid,
    /// The bytes are UTF-8 up to the byte at `offset` and not from there,
    /// so no statement was read: the facts hold no enclosure, definition,
    /// import, name list or cap, and the writer and the reader refuse facts
    /// that do.
    NotUtf8 {
        /// The offset of the first byte that is not UTF-8, counted from 0.
        offset: u64,
    },
    /// The grammar refuses the file at each of these places, in the order
    /// of their lines: the facts hold what the parser read around them, and
    /// may miss what stands near each.
    Invalid(Vec<Unparsed>),
    /// The file declares, in a comment on its first or its second line, an
    /// encoding other than UTF-8, so its text was not read: the facts hold
    /// nothing else, as those of a file that is not UTF-8.
    Encoded {
        /// The encoding that the file declares, as written.
        encoding: String,
    },
}

/// Holds one place where the grammar refuses a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unparsed {
    /// The line that the place starts on, counted from 1 as Python counts
    /// lines.
    pub line: NonZeroU32,
    /// What the parser says of the place, in its own words, for a person to
    /// read: nothing matches on them.
    pub message: String,
}

/// Names a bound that a statement of the file passed: that statement is not
/// in the facts, and what stands around it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cap {
    /// The extractor read no statement that nests deeper than `bound`, so
    /// that no nesting outruns its stack, and did not read the one that starts
    /// at `line`, reading what follows as after a statement that may bind
    /// any name: no spelling of `TYPE_CHECKING` holds past it, and each of
    /// the two lists of names is set there to names that the text does not
    /// give, [`Extent::Partial`](crate::Extent::Partial). How depth is
    /// counted, and how much text a statement past
    /// the bound takes out of the facts with it, are the extractor's own,
    /// which its version names: a file that Python runs may hit the bound,
    /// a chain of more operators than it among them, and so may a file
    /// whose brackets or strings are not well formed, whose nesting no
    /// count can bound.
    Depth {
        /// The deepest that a statement read nests, as the extractor counts
        /// depth.
        bound: u32,
        /// The line of the statement that the bound kept from the reading, counted
        /// from 1.
        line: NonZeroU32,
    },
}
