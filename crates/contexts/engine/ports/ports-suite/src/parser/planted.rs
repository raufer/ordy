// SPDX-License-Identifier: MIT OR Apache-2.0
//! The parser that lies: the in-memory form behind one lie at a time, and
//! the lies that the check of a parser must find.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::num::NonZeroU32;

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus, Unparsed};
use ports::{MemoryParser, Parser};

use super::checks::REFUSED;

/// A file that declares an encoding that is not UTF-8, in a comment on its
/// first line, and whose second line holds a byte that is not UTF-8: the
/// honest parser reads it as encoded in `latin-1`.
pub(super) const DECLARES: &[u8] = b"# coding: latin-1\nword = 'caf\xe9'\n";

/// Names the one way in which a planted parser lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lie {
    /// It lies in no way.
    None,
    /// Its facts state the content id of no bytes, whatever was asked.
    ContentOfOtherBytes,
    /// Its facts state the content id of no bytes for the file `last =
    /// True`, and for no other.
    ContentOfOtherBytesForTheLastFile,
    /// Its facts state an extractor whose version rises at each call.
    CountsItsCalls,
    /// Its facts state an extractor whose version is the bytes' length.
    ExtractorOfTheBytes,
    /// Its facts state another extractor for a file of no bytes.
    AnotherExtractorForNoBytes,
    /// It says that a file that is not UTF-8 is valid.
    ValidForNotUtf8,
    /// Its facts of a file that is not UTF-8 hold a cap.
    NotUtf8ThatSaysSomething,
    /// Once it has read a file that is not UTF-8, it reads every file
    /// that it has not read before as not UTF-8, and keeps what it gave.
    RemembersNotUtf8,
    /// It reads every file as not UTF-8 from offset 17.
    NotUtf8ForEveryFile,
    /// It reads ASCII alone: a file is not UTF-8 from its first byte above
    /// 127, wherever it holds one.
    ReadsAsciiAlone,
    /// It counts the offset of a byte that is not UTF-8 in characters.
    OffsetInCharacters,
    /// It counts the offset of a byte that is not UTF-8 from the start of
    /// the byte's line.
    OffsetInItsLine,
    /// It reads every file as encoded in `latin-1`.
    EncodedForEveryFile,
    /// It reads as encoded in `latin-1` every file that writes `latin-1`,
    /// wherever it writes it.
    EncodedWhereverTheNameIsWritten,
    /// It reads a file that declares an encoding as encoded in an encoding
    /// of no name.
    EncodedInNoEncoding,
    /// It says that a file that the grammar refuses is valid.
    ValidForWhatTheGrammarRefuses,
    /// It says that the grammar refuses a file, and names no place.
    InvalidAtNoPlace,
}

/// A parser in memory that lies in one way.
pub(super) struct Planted {
    /// The honest parser.
    honest: MemoryParser,
    /// The way in which this one lies.
    lie: Lie,
    /// How many times it was asked.
    asked: Cell<u32>,
    /// Whether it has read a file that is not UTF-8.
    met_not_utf_8: Cell<bool>,
    /// What it gave for each file, by the content id of its bytes.
    gave: RefCell<BTreeMap<ContentId, Facts>>,
}

/// Returns facts of the extractor of version 7 that say nothing but
/// `parse`.
fn saying(parse: ParseStatus) -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(7),
            content: ContentId::of(b""),
            parse,
            caps: Vec::new(),
        },
        enclosures: Vec::new(),
        definitions: Vec::new(),
        imports: Vec::new(),
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// Returns a parser of the extractor of version 7 that has read nothing
/// and lies as `lie` says. With no lie it says of `def (` that the grammar
/// refuses it on its first line, of [`DECLARES`] that it is encoded in
/// `latin-1`, and nothing of any other file.
pub(super) fn planted(lie: Lie) -> Planted {
    let refused = ParseStatus::Invalid(vec![Unparsed {
        line: NonZeroU32::MIN,
        message: "a name is expected".to_owned(),
    }]);
    let encoding = "latin-1".to_owned();
    let honest = MemoryParser::new(saying(ParseStatus::Valid))
        .with(REFUSED, saying(refused))
        .with(DECLARES, saying(ParseStatus::Encoded { encoding }));
    Planted {
        honest,
        lie,
        asked: Cell::new(0),
        met_not_utf_8: Cell::new(false),
        gave: RefCell::new(BTreeMap::new()),
    }
}

impl Planted {
    /// Returns what this parser gives for `bytes` once it has read a file
    /// that is not UTF-8: for a file that it reads for the first time,
    /// facts that say not UTF-8; and for one that it has read, what it
    /// gave.
    fn remembered(&self, bytes: &[u8], mut facts: Facts) -> Facts {
        let before = self.met_not_utf_8.get();
        if matches!(facts.header.parse, ParseStatus::NotUtf8 { .. }) {
            self.met_not_utf_8.set(true);
        } else if before {
            facts.header.parse = ParseStatus::NotUtf8 { offset: 0 };
        }
        let mut gave = self.gave.borrow_mut();
        gave.entry(ContentId::of(bytes)).or_insert(facts).clone()
    }

    /// Returns what this parser says of how far it read the file of
    /// `bytes`, where the honest parser says `honest`: the same, but where
    /// its lie is one of what a file's status is.
    fn read(&self, bytes: &[u8], honest: ParseStatus) -> ParseStatus {
        let not_utf_8 = match &honest {
            ParseStatus::NotUtf8 { offset } => usize::try_from(*offset).ok(),
            ParseStatus::Valid | ParseStatus::Invalid(_) | ParseStatus::Encoded { .. } => None,
        };
        let refused = matches!(honest, ParseStatus::Invalid(_));
        let encoded = matches!(honest, ParseStatus::Encoded { .. });
        let from = |offset: usize| ParseStatus::NotUtf8 {
            offset: u64::try_from(offset).unwrap_or(u64::MAX),
        };
        let latin_1 = || ParseStatus::Encoded {
            encoding: "latin-1".to_owned(),
        };
        let before = |at: usize| bytes.get(..at).unwrap_or_default();
        match self.lie {
            Lie::ValidForNotUtf8 if not_utf_8.is_some() => ParseStatus::Valid,
            Lie::ValidForWhatTheGrammarRefuses if refused => ParseStatus::Valid,
            Lie::InvalidAtNoPlace if refused => ParseStatus::Invalid(Vec::new()),
            Lie::EncodedInNoEncoding if encoded => ParseStatus::Encoded {
                encoding: String::new(),
            },
            Lie::NotUtf8ForEveryFile => from(17),
            Lie::ReadsAsciiAlone => bytes
                .iter()
                .position(|byte| *byte > 127)
                .map_or(honest, from),
            Lie::OffsetInCharacters => not_utf_8.map_or(honest, |at| {
                from(String::from_utf8_lossy(before(at)).chars().count())
            }),
            Lie::OffsetInItsLine => not_utf_8.map_or(honest, |at| {
                let line = before(at).iter().rposition(|byte| *byte == b'\n');
                from(at - line.map_or(0, |end| end + 1))
            }),
            Lie::EncodedForEveryFile => latin_1(),
            Lie::EncodedWhereverTheNameIsWritten
                if bytes.windows(7).any(|window| window == b"latin-1") =>
            {
                latin_1()
            }
            Lie::None
            | Lie::ContentOfOtherBytes
            | Lie::ContentOfOtherBytesForTheLastFile
            | Lie::CountsItsCalls
            | Lie::ExtractorOfTheBytes
            | Lie::AnotherExtractorForNoBytes
            | Lie::NotUtf8ThatSaysSomething
            | Lie::RemembersNotUtf8
            | Lie::ValidForNotUtf8
            | Lie::ValidForWhatTheGrammarRefuses
            | Lie::InvalidAtNoPlace
            | Lie::EncodedInNoEncoding
            | Lie::EncodedWhereverTheNameIsWritten => honest,
        }
    }
}

impl Parser for Planted {
    fn facts(&self, bytes: &[u8]) -> Facts {
        self.asked.set(self.asked.get() + 1);
        let mut facts = self.honest.facts(bytes);
        let not_utf_8 = matches!(facts.header.parse, ParseStatus::NotUtf8 { .. });
        match self.lie {
            Lie::ContentOfOtherBytes => facts.header.content = ContentId::of(b"other"),
            Lie::ContentOfOtherBytesForTheLastFile => {
                if bytes == b"last = True\n" {
                    facts.header.content = ContentId::of(b"other");
                }
            }
            Lie::CountsItsCalls => facts.header.extractor = Extractor::new(self.asked.get()),
            Lie::ExtractorOfTheBytes => {
                let length = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
                facts.header.extractor = Extractor::new(length);
            }
            Lie::AnotherExtractorForNoBytes => {
                if bytes.is_empty() {
                    facts.header.extractor = Extractor::new(8);
                }
            }
            Lie::NotUtf8ThatSaysSomething => {
                if not_utf_8 {
                    let (bound, line) = (1, NonZeroU32::MIN);
                    facts.header.caps.push(Cap::Depth { bound, line });
                }
            }
            Lie::RemembersNotUtf8 => return self.remembered(bytes, facts),
            Lie::None
            | Lie::ValidForNotUtf8
            | Lie::NotUtf8ForEveryFile
            | Lie::ReadsAsciiAlone
            | Lie::OffsetInCharacters
            | Lie::OffsetInItsLine
            | Lie::EncodedForEveryFile
            | Lie::EncodedWhereverTheNameIsWritten
            | Lie::EncodedInNoEncoding
            | Lie::ValidForWhatTheGrammarRefuses
            | Lie::InvalidAtNoPlace => {}
        }
        facts.header.parse = self.read(bytes, facts.header.parse);
        facts
    }
}
