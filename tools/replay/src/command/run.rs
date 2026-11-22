// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command: the command line read, each file read through the reader that it is given, the comparison, and what it prints with its exit.

use super::args::{USAGE, parse};
use super::report::{failed, lines};
use crate::compare::{Failure, compare};
use crate::{Answers, Unread, explained, import_linter, records};

/// What the command gives: the lines for standard output, the lines for standard error, and the exit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// Each line for standard output.
    pub out: Vec<String>,
    /// Each line for standard error.
    pub err: Vec<String>,
    /// The exit: `0`, `1` or `2`.
    pub exit: u8,
}

impl Ran {
    /// Returns a run that failed, with `line` on standard error.
    fn failed(line: String) -> Self {
        Self {
            out: Vec::new(),
            err: vec![line],
            exit: Failure::EXIT,
        }
    }
}

/// Returns the text of the file at `path` through `read`, read by `reader`, or the line that says why not.
fn side<T>(
    path: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
    reader: fn(&str) -> Result<T, Unread>,
) -> Result<T, String> {
    let text =
        read(path).map_err(|said| format!("error: the file `{path}` cannot be read: {said}"))?;
    reader(&text).map_err(|unread| format!("error: `{path}`, {unread}"))
}

/// Answers `words`, the words after the program's name, reading each file that they name through `read`.
///
/// A command line that the comparer does not take, a file that cannot be
/// read or that is not of its format, and a comparison that gives no
/// outcome each exit `2`, with one line or more on standard error. Otherwise
/// the lines of the comparison go to standard output, and the exit is the
/// outcome's.
#[must_use]
pub fn run(words: &[String], read: &dyn Fn(&str) -> Result<String, String>) -> Ran {
    let Some(asked) = parse(words) else {
        return Ran::failed(format!(
            "error: the command line is not one that the comparer takes; {USAGE}"
        ));
    };
    let sides: Result<(Answers, Answers), String> = side(&asked.oracle, read, import_linter::read)
        .and_then(|oracle| {
            side(&asked.records, read, records::read).map(|engine| (oracle, engine))
        });
    let explanations = match &asked.explained {
        None => Ok(Vec::new()),
        Some(path) => side(path, read, explained::read),
    };
    let ((oracle, engine), explanations) = match (sides, explanations) {
        (Ok(sides), Ok(explanations)) => (sides, explanations),
        (Err(line), _) | (_, Err(line)) => return Ran::failed(line),
    };
    match compare(&oracle, &engine, &explanations) {
        Ok(comparison) => Ran {
            out: lines(&comparison),
            err: Vec::new(),
            exit: comparison.outcome.exit(),
        },
        Err(failure) => Ran {
            out: Vec::new(),
            err: failed(&failure),
            exit: Failure::EXIT,
        },
    }
}
