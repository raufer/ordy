// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads one file's bytes under the grammar of a version of Python.

use ruff_python_ast::PythonVersion;
use ruff_python_parser::{Mode, ParseOptions};

use super::answer::{Kind, Syntax, SyntaxError};
use super::python::Python;

/// Reads `bytes`, one file's, as a module under the grammar of `python`, and
/// returns what it found.
///
/// Bytes that are not UTF-8 are not read at all. The parser reads a file
/// whole whatever it meets, so every place that the grammar refuses is
/// given, and not only the first. A statement that Python refuses for where
/// it stands, and not for how it is written, is no syntax error here: the
/// parser admits `lazy import` inside a function, which Python 3.15 refuses
/// when it compiles the file.
///
/// # Examples
///
/// ```
/// use importa_parse_ruff::{Kind, Python, Syntax, read};
///
/// let file = b"lazy import json\n";
///
/// assert_eq!(read(file, Python::new(3, 15)), Syntax::Valid);
/// let Syntax::Invalid(errors) = read(file, Python::new(3, 14)) else {
///     panic!("Python 3.14 has no lazy import");
/// };
/// assert_eq!(errors.iter().map(|error| error.kind).collect::<Vec<_>>(), [Kind::Unsupported]);
/// ```
#[must_use]
pub fn read(bytes: &[u8], python: Python) -> Syntax {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(error) => {
            return Syntax::NotUtf8 {
                offset: error.valid_up_to(),
            };
        }
    };
    let (major, minor) = python.numbers();
    let options =
        ParseOptions::from(Mode::Module).with_target_version(PythonVersion { major, minor });
    let parsed = ruff_python_parser::parse_unchecked(text, options);
    let invalid = parsed.errors().iter().map(|error| SyntaxError {
        line: line_of(text, error.location.start().to_usize()),
        kind: Kind::Error,
        message: error.error.to_string(),
    });
    let unsupported = parsed
        .unsupported_syntax_errors()
        .iter()
        .map(|error| SyntaxError {
            line: line_of(text, error.range.start().to_usize()),
            kind: Kind::Unsupported,
            message: error.to_string(),
        });
    let mut errors: Vec<SyntaxError> = invalid.chain(unsupported).collect();
    if errors.is_empty() {
        return Syntax::Valid;
    }
    errors.sort();
    Syntax::Invalid(errors)
}

/// Returns the line, counted from 1, that holds the byte at `offset` of
/// `text`, as Python counts lines: `\n`, `\r\n` and a bare `\r` each end
/// one. An offset at the end of the text, or past it, is on the text's last
/// line, as Python reports a place at the end of a file, whether or not the
/// text ends in a line end. The parser offers no index of lines of its own,
/// so the count is made here.
fn line_of(text: &str, offset: usize) -> usize {
    let bytes = text.as_bytes();
    let at = offset.min(bytes.len().saturating_sub(1));
    let before = bytes.get(..at).unwrap_or(bytes);
    let ends = before
        .iter()
        .enumerate()
        .filter(|(place, byte)| {
            **byte == b'\n' || (**byte == b'\r' && bytes.get(place + 1) != Some(&b'\n'))
        })
        .count();
    ends + 1
}
