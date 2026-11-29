// SPDX-License-Identifier: MIT OR Apache-2.0
//! A skill's front matter: the block of YAML between two `---` lines that
//! its index opens with, which a harness reads to list the skill.
//!
//! The block is the one that the parser of Markdown reads as front matter
//! on the index's first line ([`blocks`]), and its text is read by a parser
//! of YAML (`serde-saphyr`, its booleans and its indentation strict), never
//! by hand: a key, a
//! quoted text and a text folded over several lines are what that parser
//! says they are. That parser of Markdown also takes a line of `...` for
//! the block's end, which a harness does not: a block that such a line
//! closes is no front matter here. A description is counted without the
//! line end that a block of YAML puts after its last line.

use serde_json::{Map, Value};

use crate::stages::guides::markdown::blocks::{self, Kind};
use crate::stages::guides::roster::Guide;

/// The key that names the skill.
pub const NAME: &str = "name";

/// The key that says what the skill covers and when to open it.
pub const DESCRIPTION: &str = "description";

/// The line that closes a front matter, as it opens it.
const CLOSES: &str = "---";

/// Names what an index's front matter is.
#[derive(Clone, Debug, PartialEq)]
pub enum Front {
    /// The index does not open with front matter that a `---` line closes.
    Missing,
    /// The block is no YAML, or no mapping of keys to values.
    Unread,
    /// The block's keys, each with its value.
    Read(Map<String, Value>),
}

impl Front {
    /// Returns the text of the key `key`, when the front matter was read
    /// and holds it as a text.
    #[must_use]
    pub fn text(&self, key: &str) -> Option<&str> {
        match self {
            Self::Read(keys) => keys.get(key).and_then(Value::as_str),
            Self::Missing | Self::Unread => None,
        }
    }

    /// Returns the description as it is counted, when the front matter was
    /// read and holds one as a text.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.text(DESCRIPTION).map(counted)
    }
}

/// Returns a description as it is counted: without the line ends that
/// close it, which a block of YAML adds after its last line.
#[must_use]
pub fn counted(description: &str) -> &str {
    description.trim_end_matches(['\n', '\r'])
}

/// Reads the front matter of a skill's index.
#[must_use]
pub fn read(index: &Guide) -> Front {
    let blocks = blocks::read(&index.text, index.options());
    let Some(block) = blocks
        .first()
        .filter(|block| block.kind == Kind::Front && block.line == 1)
    else {
        return Front::Missing;
    };
    // The first line after the opening one that could close the block is
    // the one that the parser closed it with.
    let closing = index
        .text
        .lines()
        .skip(1)
        .map(str::trim_end)
        .find(|line| matches!(*line, CLOSES | "..."));
    if closing != Some(CLOSES) {
        return Front::Missing;
    }
    let parsed = serde_saphyr::from_str_with_options::<Value>(
        &block.text,
        serde_saphyr::options! { strict_booleans: true, strict_indentation: true },
    );
    match parsed {
        Ok(Value::Object(keys)) => Front::Read(keys),
        Ok(
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) | Value::Array(_),
        )
        | Err(_) => Front::Unread,
    }
}
