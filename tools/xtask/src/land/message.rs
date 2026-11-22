// SPDX-License-Identifier: MIT OR Apache-2.0
//! The squashed commit's message, which `land` composes and nothing else
//! writes: the subject is the title and ` (#<number>)`; the body is the text
//! of the description's `## Task`, then each trailer of [`KEPT`] once, then
//! each distinct `Co-Authored-By` line, with a blank line between the task
//! and the trailers, which make the message's last paragraph. The trailers
//! of each key are sorted by their value, so that the order of the branch's
//! commits does not move the message.

use crate::known::branch::{KNOWN_FINDING, TEST_CHANGE, Trailer};
use crate::stages::guides::standing::moved::ACK;

use super::description;

/// The trailers of the branch's commits that the message keeps, each once,
/// in this order of their keys.
pub const KEPT: [&str; 3] = [TEST_CHANGE, KNOWN_FINDING, ACK];

/// The trailer that names who wrote a commit with its author, each distinct
/// one kept after [`KEPT`].
pub const CO_AUTHOR: &str = "Co-Authored-By";

/// The section whose text is the body's first paragraphs.
pub const TASK: &str = "Task";

/// Holds the squashed commit's message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Its first line.
    pub subject: String,
    /// What follows the blank line after the subject; empty for none.
    pub body: String,
    /// The trailers that `land` wrote as the body's last paragraph, each
    /// `Key: value`, in their order.
    pub trailers: Vec<String>,
}

impl Message {
    /// Returns the message's lines, as `git log` would print them.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.subject.clone()];
        if !self.body.is_empty() {
            lines.push(String::new());
            lines.extend(self.body.lines().map(str::to_owned));
        }
        lines
    }
}

/// Returns the message of the squashed pull request `number`, whose title
/// is `title` and description `description`, from the trailers of its
/// commits that are no merge.
#[must_use]
pub fn composed(title: &str, number: u64, description: &str, trailers: &[Trailer]) -> Message {
    let task = description::section(description, TASK).unwrap_or_default();
    let mut kept = Vec::new();
    for key in KEPT.iter().chain(&[CO_AUTHOR]) {
        let mut values: Vec<&str> = trailers
            .iter()
            .filter(|trailer| trailer.is(key) && !trailer.value.is_empty())
            .map(|trailer| trailer.value.as_str())
            .collect();
        values.sort_unstable();
        values.dedup();
        kept.extend(values.iter().map(|value| format!("{key}: {value}")));
    }
    let body: Vec<String> = [task, kept.join("\n")]
        .into_iter()
        .filter(|paragraph| !paragraph.is_empty())
        .collect();
    Message {
        subject: format!("{title} (#{number})"),
        body: body.join("\n\n"),
        trailers: kept,
    }
}
