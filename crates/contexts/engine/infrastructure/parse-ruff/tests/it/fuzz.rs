// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor's fuzz, seeded: no input makes it panic, every input is
//! answered with facts that encode and read back, and the same input is
//! answered the same twice. The seeds are fixed, so a failure repeats, and
//! each test counts what its inputs were read as, so that inputs that stop
//! reaching the parser, or its walk, are red.

use facts::{Facts, ParseStatus};
use importa_parse_ruff::extract;

/// The sources that the mutations start from: the public sample of the
/// benchmark, and the three sources of the goldens.
const SOURCES: [&str; 4] = [
    include_str!("../../benches/sample/grammar.py"),
    include_str!("goldens/plugin.py"),
    include_str!("goldens/settings.py"),
    include_str!("goldens/package.py"),
];

/// Pieces of Python that a drawn text is made of: keywords, names,
/// brackets, operators, strings, line ends and indentation.
const PIECES: [&str; 64] = [
    "import ",
    "from ",
    "as ",
    "lazy ",
    "a",
    "b.c",
    ".",
    "..",
    "*",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    ":",
    ",",
    ";",
    "=",
    "+=",
    "-=",
    ":=",
    "->",
    "@",
    "\n",
    "\n    ",
    "\n        ",
    "\r\n",
    "\r",
    "\t",
    " ",
    "\\\n",
    "#c\n",
    "if ",
    "elif ",
    "else",
    "try",
    "except ",
    "finally",
    "class ",
    "def ",
    "lambda ",
    "yield ",
    "for ",
    "in ",
    "while ",
    "with ",
    "match ",
    "case ",
    "not ",
    "del ",
    "type ",
    "async ",
    "await ",
    "TYPE_CHECKING",
    "__all__",
    "__lazy_modules__",
    "\"s\"",
    "f\"{",
    "}\"",
    "t\"{",
    "é",
    "\u{feff}",
    "pass",
];

/// What a set of answers held, counted.
#[derive(Default)]
struct Census {
    /// The answers whose file is valid.
    valid: usize,
    /// The answers whose file the grammar refuses somewhere.
    invalid: usize,
    /// The answers whose file is not UTF-8.
    not_utf8: usize,
    /// The imports of all the answers.
    imports: usize,
    /// The definitions of all the answers.
    definitions: usize,
}

impl Census {
    /// Counts `facts`.
    fn count(&mut self, facts: &Facts) {
        match facts.header.parse {
            ParseStatus::Valid => self.valid += 1,
            ParseStatus::Invalid(_) => self.invalid += 1,
            ParseStatus::NotUtf8 { .. } => self.not_utf8 += 1,
        }
        self.imports += facts.imports.len();
        self.definitions += facts.definitions.len();
    }
}

/// Returns the facts of `bytes`, after asserting that a second reading of
/// the same bytes gives the same facts, and that the facts encode and read
/// back as written.
fn assert_answered(bytes: &[u8]) -> Facts {
    let facts = extract(bytes);
    assert_eq!(extract(bytes), facts, "{bytes:?}");
    let encoded = facts.encode();
    let read = encoded.as_deref().map(Facts::decode);
    assert_eq!(read, Ok(Ok(facts.clone())), "{bytes:?}");
    facts
}

/// Returns `source` after one drawn mutation: a run of bytes removed, a
/// line written twice, two lines exchanged, a piece of [`PIECES`] put in,
/// one byte set to a drawn value, or the text cut short.
fn mutated(source: &str, random: &mut fastrand::Rng) -> Vec<u8> {
    let mut bytes = source.as_bytes().to_vec();
    let at = random.usize(..bytes.len().max(1));
    match random.u8(..6) {
        0 => {
            let end = (at + random.usize(..40)).min(bytes.len());
            bytes.drain(at.min(end)..end);
        }
        1 => {
            let lines: Vec<&str> = source.split_inclusive('\n').collect();
            let twice = random.usize(..lines.len());
            let mut text = String::new();
            for (line, written) in lines.iter().enumerate() {
                text.push_str(written);
                if line == twice {
                    text.push_str(written);
                }
            }
            bytes = text.into_bytes();
        }
        2 => {
            let mut lines: Vec<&str> = source.split_inclusive('\n').collect();
            let (one, two) = (random.usize(..lines.len()), random.usize(..lines.len()));
            lines.swap(one, two);
            bytes = lines.concat().into_bytes();
        }
        3 => {
            let piece = random.choice(PIECES).unwrap_or_default();
            for (offset, byte) in piece.bytes().enumerate() {
                bytes.insert((at + offset).min(bytes.len()), byte);
            }
        }
        4 => {
            if let Some(byte) = bytes.get_mut(at) {
                *byte = random.u8(..);
            }
        }
        _ => bytes.truncate(at),
    }
    bytes
}

/// No bytes make the extractor panic, and what it answers encodes and reads back.
///
/// Scenario: the extractor is given 1,200 byte strings of up to 95 bytes of any value, drawn from seed 1.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written;
/// - some inputs are answered as not UTF-8, some as refused by the grammar and some as valid.
#[test]
fn no_bytes_make_the_extractor_panic_and_what_it_answers_reads_back() {
    let mut random = fastrand::Rng::with_seed(1);
    let mut census = Census::default();

    for _ in 0..1_200 {
        let length = random.usize(..96);
        let bytes: Vec<u8> = (0..length).map(|_| random.u8(..)).collect();
        census.count(&assert_answered(&bytes));
    }

    assert!(
        census.not_utf8 > 0 && census.invalid > 0 && census.valid > 0,
        "{} {} {}",
        census.not_utf8,
        census.invalid,
        census.valid
    );
}

/// No text made of pieces of Python makes the extractor panic, and such texts reach its reading of statements.
///
/// Scenario: the extractor is given 1,500 texts drawn from seed 2, each made of up to 40 pieces of Python in a drawn order: keywords, names, brackets, operators, strings, line ends and indentation.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written;
/// - some texts are valid and some are refused by the grammar;
/// - the answers hold a hundred imports or more, and a hundred definitions or more, so that the texts reach what reads them.
#[test]
fn no_text_made_of_pieces_of_python_makes_the_extractor_panic() {
    let mut random = fastrand::Rng::with_seed(2);
    let mut census = Census::default();

    for _ in 0..1_500 {
        let pieces = random.usize(..41);
        let text: String = (0..pieces)
            .map(|_| PIECES[random.usize(..PIECES.len())])
            .collect();
        census.count(&assert_answered(text.as_bytes()));
    }

    assert!(
        census.valid > 0 && census.invalid > 0,
        "{} {}",
        census.valid,
        census.invalid
    );
    assert!(
        census.imports >= 100 && census.definitions >= 100,
        "{} {}",
        census.imports,
        census.definitions
    );
}

/// No mutation of a real source makes the extractor panic, and most of a mutated source is still read.
///
/// Scenario: the members are four sources, the public sample of the benchmark and the three sources of the goldens; each is mutated 100 times from seed 3, one mutation each time: a run of bytes removed, a line written twice, two lines exchanged, a piece of Python put in, one byte set to a drawn value, or the text cut short.
///
/// Expected behavior:
/// - each source as it is written is valid, and holds an import;
/// - the extractor answers every mutated input, the same twice, with facts that encode and read back as written;
/// - some mutated inputs are valid and some are refused by the grammar;
/// - the answers hold more imports than there are inputs.
#[test]
fn no_mutation_of_a_real_source_makes_the_extractor_panic() {
    let mut random = fastrand::Rng::with_seed(3);
    let mut census = Census::default();

    for source in SOURCES {
        let written = assert_answered(source.as_bytes());
        assert_eq!(written.header.parse, ParseStatus::Valid);
        assert_ne!(written.imports, []);
        for _ in 0..100 {
            census.count(&assert_answered(&mutated(source, &mut random)));
        }
    }

    assert!(
        census.valid > 0 && census.invalid > 0,
        "{} {}",
        census.valid,
        census.invalid
    );
    assert!(census.imports > 400, "{}", census.imports);
}
