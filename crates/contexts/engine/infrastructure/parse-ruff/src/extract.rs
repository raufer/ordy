// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor: one file's bytes read into its facts.

use facts::{Cap, ContentId, Extractor, Facts, Header, ParseStatus};

use crate::encoding::declared;
use crate::syntax::{DEPTH, fits, parse, stopped, too_deep, too_long};
use crate::text::Lines;
use crate::walk::{Read, read};

/// The extractor that this crate is, by the version that its facts state.
///
/// Every change to what [`extract`] gives for some bytes raises it: a change
/// to what is read, to the parser's pin, to the version of one of Unicode's
/// tables that the parser reads names with, to the grammar that a file is
/// read under, or to a bound.
pub const EXTRACTOR: Extractor = Extractor::new(2);

/// The crates of Unicode's tables that the parser reads names with, each at
/// the version that [`EXTRACTOR`] was made with: which characters a name
/// may hold, the form that a name is normalised to, and the names of
/// characters. A table that moves may read a file otherwise, so a test
/// holds the lock file to each of these versions, and fails until
/// [`EXTRACTOR`] is raised with the table.
#[cfg(test)]
pub(crate) const TABLES: [(&str, &str); 3] = [
    ("ruff_unicode_names2", "0.0.22"),
    ("unicode-ident", "1.0.27"),
    ("unicode-normalization", "0.1.26"),
];

/// The stack that a file is parsed and read on, in bytes: 16 MiB, twice and
/// more what a statement at the bound, [`DEPTH`], takes in the way of
/// nesting that costs most, read without optimisation.
pub(crate) const STACK: usize = 16 << 20;

/// Returns the facts of the file whose bytes are `bytes`: a function of the
/// bytes and of [`EXTRACTOR`] alone, which takes no path, no setting and no
/// other file, and keeps nothing from one call to the next.
///
/// The parse status says how far the bytes were read:
///
/// - a file that declares an encoding other than UTF-8, in a comment on its
///   first or its second line as Python reads one, is not read, and neither
///   are bytes that are not UTF-8: the facts hold nothing but their header;
/// - a file of more bytes than the parser counts, 4,294,967,295, is not read
///   either, and is refused on its first line in the parser's words;
/// - any other file is read whole under the grammar of Python 3.15, whatever
///   the parser meets, with each place that the grammar refuses.
///
/// A statement at the top of the file that nests deeper than [`DEPTH`], or
/// from which on the text is not well formed and could, ends the reading:
/// the facts hold what stands before it, and one [`Cap::Depth`] with its
/// line. The parser runs on a stack of its own, sized for the bound, so
/// that no input outruns it; where the system gives no thread for one, it
/// runs on the caller's. Nothing that Python refuses for where a statement
/// stands is refused here: the parser admits a `lazy import` inside a
/// function, and the facts say where it stands.
///
/// # Examples
///
/// ```
/// use ordy_parse_ruff::{EXTRACTOR, extract};
///
/// let facts = extract(b"import typing\nif typing.TYPE_CHECKING:\n    from os import PathLike\nlazy import json\n");
///
/// assert!(facts.whole(EXTRACTOR));
/// assert_eq!(facts.imports.len(), 3);
/// assert_eq!(facts.imports[1].binds(), Some("PathLike"));
/// assert!(facts.imports[2].lazy);
/// ```
#[must_use]
pub fn extract(bytes: &[u8]) -> Facts {
    let content = ContentId::of(bytes);
    if let Some(encoding) = declared(bytes) {
        return facts(
            content,
            ParseStatus::Encoded { encoding },
            None,
            Read::default(),
        );
    }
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
    // What is read is the text before the statement that ends the reading,
    // and that statement starts a line: its line is the one after the last
    // of the text that is read.
    let cut = too_deep(text);
    let within = cut.map_or(text, |cut| text.get(..cut).unwrap_or_default());
    let lines = Lines::of(within);
    let cap = cut.map(|cut| Cap::Depth {
        bound: DEPTH,
        line: lines.place(cut).line,
    });
    // A parser that stops with a panic is answered as a place that it
    // refuses, in the words that it stopped with.
    let (parse, said) = on_a_stack_of_its_own(|| reading(within, &lines))
        .unwrap_or_else(|said| (stopped(said), Read::default()));
    facts(content, parse, cap, said)
}

/// Returns what `read` gives, run on a thread whose stack holds [`STACK`]
/// bytes, so that the depth of a text is spent there and never on the
/// caller's stack; or, where `read` stops with a panic, the words that it
/// stopped with. Where the system gives no thread, `read` runs on the
/// caller's stack, which then must hold it. A build that aborts on a panic,
/// as the program's does under the workspace's profile `dist`, ends the
/// process there, and this catch is idle: the bounds that the reading
/// keeps are what stand between an input and the end of the process.
pub(crate) fn on_a_stack_of_its_own<T: Send>(read: impl Fn() -> T + Sync) -> Result<T, String> {
    std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, &read);
        match spawned.map(std::thread::ScopedJoinHandle::join) {
            Ok(Ok(answer)) => Ok(answer),
            Ok(Err(stopped)) => Err(stopped
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| stopped.downcast_ref::<&str>().copied())
                .unwrap_or("The parser stopped before the end of the file")
                .to_owned()),
            Err(_) => Ok(read()),
        }
    })
}

/// Returns the parse status of `text` and what its statements say.
fn reading(text: &str, lines: &Lines<'_>) -> (ParseStatus, Read) {
    let tree = parse(text);
    let said = read(tree.statements(), lines);
    (tree.status(lines), said)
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
        enclosures: said.enclosures,
        definitions: said.definitions,
        imports: said.imports,
        lazy_modules: said.lazy_modules,
        all: said.all,
    }
}
