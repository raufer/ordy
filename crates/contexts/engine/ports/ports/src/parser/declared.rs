// SPDX-License-Identifier: MIT OR Apache-2.0
//! The encoding that a file declares for itself, by the form that Python
//! publishes for a declaration: what a parser's answer that a file is
//! encoded is held to, by the in-memory form and by the suite alike.

/// The names under which a file declares UTF-8 that are held here, each
/// written in small letters with `-` for each `_`: Python's own names and
/// aliases for the codec of UTF-8, and the name of the one that reads
/// UTF-8 past a byte order mark. A name that opens with `utf-8-` declares
/// UTF-8 too, as Python's tokenizer reads it.
const UTF_8: [&str; 6] = ["utf-8", "utf8", "u8", "utf", "cp65001", "utf8-sig"];

/// Returns the encoding that the file of `bytes` declares, as written,
/// where it declares one and it is none of the names of UTF-8 that are
/// held here.
///
/// A declaration is read by the form that Python publishes for one. It
/// stands on the file's first line, or on its second where the first holds
/// a comment or nothing but spaces, tabs and form feeds; a line ends at a
/// line feed, at a carriage return, or at the two together, and a byte
/// order mark of UTF-8 before the first line is passed over. The line
/// holds a comment and nothing before it but spaces, tabs and form feeds.
/// In the comment `coding` is followed by `:` or `=`, then by spaces or
/// tabs, then by the name: letters of ASCII, digits, `-`, `_` and `.`,
/// one or more, as far as they go. The first `coding` of the line that is
/// followed so gives the name, and a first line that gives one is the
/// declaration, whatever the second holds.
///
/// A file that declares UTF-8 declares no other encoding: the names held
/// here for UTF-8, in any case of their letters and with `_` or `-`, are
/// `utf-8`, `utf8`, `u8`, `utf`, `cp65001` and `utf8-sig`, and any name
/// that opens with `utf-8-`. Python reads UTF-8 under further names, and
/// those are a parser's own to know: for such a name this gives the name,
/// and a parser that reads the file's text is right.
///
/// # Examples
///
/// ```
/// use ordy_ports::declared_encoding;
///
/// let program = b"#!/usr/bin/env python\n# -*- coding: latin-1 -*-\nimport os\n";
///
/// assert_eq!(declared_encoding(program), Some("latin-1"));
/// assert_eq!(declared_encoding(b"# -*- coding: utf-8 -*-\nimport os\n"), None);
/// assert_eq!(declared_encoding(b"import os\n# coding: latin-1\n"), None);
/// ```
#[must_use]
pub fn declared_encoding(bytes: &[u8]) -> Option<&str> {
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let (first, rest) = line(text);
    let name = match named(first) {
        Line::Names(name) => name,
        Line::Code => return None,
        Line::Silent => match named(line(rest).0) {
            Line::Names(name) => name,
            Line::Code | Line::Silent => return None,
        },
    };
    let name = std::str::from_utf8(name).ok()?;
    let normal = name.to_ascii_lowercase().replace('_', "-");
    let utf_8 = UTF_8.contains(&normal.as_str()) || normal.starts_with("utf-8-");
    (!utf_8).then_some(name)
}

/// Returns the first line of `text`, without its end, and what stands after
/// that end: a line feed, a carriage return, or the two together.
fn line(text: &[u8]) -> (&[u8], &[u8]) {
    let Some(end) = text.iter().position(|byte| matches!(byte, b'\n' | b'\r')) else {
        return (text, &[]);
    };
    let together = text.get(end..end + 2) == Some(b"\r\n".as_slice());
    let after = if together { end + 2 } else { end + 1 };
    (
        text.get(..end).unwrap_or_default(),
        text.get(after..).unwrap_or_default(),
    )
}

/// What one of a file's first two lines says of its encoding.
enum Line<'file> {
    /// A comment that names an encoding.
    Names(&'file [u8]),
    /// A comment that names none, or a line of nothing but spaces, tabs
    /// and form feeds: the next line may name one.
    Silent,
    /// Anything else: no line after it names the encoding.
    Code,
}

/// Returns what `line` says of the file's encoding.
fn named(line: &[u8]) -> Line<'_> {
    let Some(start) = line
        .iter()
        .position(|byte| !matches!(byte, b' ' | b'\t' | b'\x0c'))
    else {
        return Line::Silent;
    };
    let comment = line.get(start..).unwrap_or_default();
    if comment.first() != Some(&b'#') {
        return Line::Code;
    }
    let mut rest = comment;
    while let Some(at) = rest.windows(6).position(|window| window == b"coding") {
        let after = rest.get(at + 6..).unwrap_or_default();
        if let Some(b':' | b'=') = after.first() {
            let name = after.get(1..).unwrap_or_default();
            let skipped = name
                .iter()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            let name = name.get(skipped..).unwrap_or_default();
            let length = name
                .iter()
                .take_while(|byte| {
                    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.')
                })
                .count();
            if length > 0 {
                return Line::Names(name.get(..length).unwrap_or_default());
            }
        }
        rest = after;
    }
    Line::Silent
}
