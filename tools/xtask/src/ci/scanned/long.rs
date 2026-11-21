// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lines of the stream that are longer than the scanner can be relied
//! on in.
//!
//! Handed the stream with an empty line after each of its lines, the
//! scanner ends each of its pieces at a line's end, unless the line runs on
//! past the 25,000 bytes that it reads ahead for one: such a line it cuts,
//! and a match of one line that lies across the cut is not found. That
//! limit stays. So the run is told of each such line: the file whose diff
//! holds it, or the commit whose header or message does, and never what the
//! line holds.

use std::collections::BTreeSet;

use super::stream::{Part, Read};

/// The bytes of a line of the stream, without its line end, past which the
/// scanner may cut the line. The job counts the lines that hold more with
/// this number, and the tool's tests hold the two equal.
pub const LIMIT: usize = 25_000;

/// Why the run is told of such a line.
const WHY: &str = "Inside such a line the secret scanner does not find a match that lies across the end of one of the pieces in which it reads, so this run does not show that the line holds no secret.";

/// The lines of `stream` that hold more than [`LIMIT`] bytes, by the line,
/// from 1.
#[must_use]
pub fn lines(stream: &str) -> BTreeSet<usize> {
    stream
        .split('\n')
        .enumerate()
        .filter(|(_, line)| line.len() > LIMIT)
        .map(|(index, _)| index + 1)
        .collect()
}

/// What the run is told of the lines of `long`, each placed by `read`: one
/// sentence for each file whose diff holds such a line, and one for each
/// commit whose header or message does. A file of `unnamed`, whose name the
/// scanner matched, is not named: its commit is.
#[must_use]
pub fn notes(read: &Read, long: &BTreeSet<usize>, unnamed: &BTreeSet<&str>) -> Vec<String> {
    let mut notes = BTreeSet::new();
    for line in long {
        let holds = match read.placed.get(line).and_then(Option::as_ref) {
            None => "the stream, before its first commit,".to_owned(),
            Some(place) => {
                let commit = super::short(&place.commit);
                match &place.part {
                    Part::Shown => format!("the header or the message of the commit `{commit}`"),
                    Part::Added(file, _)
                    | Part::Removed(file, _)
                    | Part::Kept(file, _)
                    | Part::Above(file)
                    | Part::Named(file)
                    | Part::Unread(file) => {
                        if unnamed.contains(file.as_str()) {
                            format!(
                                "what git prints of a file of the commit `{commit}`, whose name the scanner matches,"
                            )
                        } else {
                            format!("what git prints of `{file}`")
                        }
                    }
                }
            }
        };
        notes.insert(format!(
            "{holds} holds a line longer than 25,000 bytes. {WHY}"
        ));
    }
    notes.into_iter().collect()
}

#[cfg(test)]
mod tests;
