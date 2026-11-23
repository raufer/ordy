// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor: one file's bytes read into its facts.

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus};

use crate::syntax::{DEPTH, fits, parse, too_deep, too_long};
use crate::text::Lines;
use crate::walk::{Read, read};

/// The extractor that this crate is, by the version that its facts state.
///
/// Every change to what [`extract`] gives for some bytes raises it: a change
/// to what is read, to the parser's pin, to the grammar that a file is read
/// under, or to a bound.
pub const EXTRACTOR: Extractor = Extractor::new(1);

/// Returns the facts of the file whose bytes are `bytes`: a function of the
/// bytes and of [`EXTRACTOR`] alone, which takes no path, no setting and no
/// other file, and keeps nothing from one call to the next.
///
/// The parse status says how far the bytes were read:
///
/// - bytes that are not UTF-8 are not read, and the facts hold nothing but
///   their header;
/// - a file of more bytes than the parser counts, 4,294,967,295, is not read
///   either, and is refused on its first line in the parser's words;
/// - any other file is read whole under the grammar of Python 3.15, whatever
///   the parser meets, with each place that the grammar refuses.
///
/// A statement at the top of the file that nests deeper than [`DEPTH`] ends
/// the reading: the facts hold what stands before it, and one
/// [`Cap::Depth`] with its line. Nothing that Python refuses for where a
/// statement stands is refused here: the parser admits a `lazy import`
/// inside a function, and the facts say where it stands.
///
/// # Examples
///
/// ```
/// use importa_parse_ruff::{EXTRACTOR, extract};
///
/// let facts = extract(b"if TYPE_CHECKING:\n    from typing import Any\nlazy import json\n");
///
/// assert_eq!(facts.header.extractor, EXTRACTOR);
/// assert_eq!(facts.imports.len(), 2);
/// assert_eq!(facts.imports[0].binds(), Some("Any"));
/// assert!(facts.imports[1].lazy);
/// ```
#[must_use]
pub fn extract(bytes: &[u8]) -> Facts {
    let content = ContentId::of(bytes);
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            let offset = u64::try_from(error.valid_up_to()).unwrap_or(u64::MAX);
            return facts(
                content,
                ParseStatus::NotUtf8 { offset },
                None,
                Read::default(),
            );
        }
    };
    if !fits(text.len()) {
        return facts(content, too_long(), None, Read::default());
    }
    let lines = Lines::of(text);
    let (read_text, cap) = match too_deep(text) {
        Some(cut) => {
            let cap = Cap::Depth {
                bound: DEPTH,
                line: lines.place(cut).line,
            };
            (text.get(..cut).unwrap_or_default(), Some(cap))
        }
        None => (text, None),
    };
    let tree = parse(read_text);
    let said = read(tree.statements(), &lines);
    facts(content, tree.status(&lines), cap, said)
}

/// Returns the facts of the bytes of `content`, read as far as `parse` and
/// `cap` say, with what their statements said.
fn facts(content: ContentId, parse: ParseStatus, cap: Option<Cap>, said: Read) -> Facts {
    Facts {
        header: Header {
            extractor: EXTRACTOR,
            content,
            parse,
            caps: cap.into_iter().collect(),
        },
        definitions: said.definitions,
        imports: said.imports,
        lazy_modules: said.lazy_modules,
        all: said.all,
    }
}
