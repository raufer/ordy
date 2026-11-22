// SPDX-License-Identifier: MIT OR Apache-2.0
//! The scanner's reports, read as each match with its rule and the lines of
//! the stream that it spans.
//!
//! The job hands the scanner the stream twice. Once with an empty line
//! after each of its lines: the stream's line `n` is then the scanner's
//! line `2n - 1`, and the empty line after it is `2n`, so a line of that
//! report is the stream's by halving ([`of_stream`]). And once plain: a
//! line of that report is the stream's line. A match of either report is a
//! match, and one that both hold is one finding, or one note.

use serde_json::Value;

use crate::finding::sentence;
use crate::json;

/// Holds one match of the scanner's report.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    /// The first line of the stream that it spans, from 1.
    pub start: usize,
    /// The last line that it spans.
    pub end: usize,
    /// The scanner's rule.
    pub rule: String,
}

/// The stream's line of a line that the scanner reports. The scanner is
/// handed the stream with an empty line after each of its lines, so the
/// stream's line `n` is the scanner's line `2n - 1` and the empty line
/// after it is `2n`: both are the stream's line `n`.
#[must_use]
pub fn of_stream(reported: usize) -> usize {
    reported.div_ceil(2)
}

/// Reads a report as the matches that it holds, or says why it is none.
pub type Reader = fn(&str) -> Result<Vec<Found>, String>;

/// Reads the report of the scan in which the scanner was handed the stream
/// with an empty line after each of its lines: each line of it is given as
/// the stream's line ([`of_stream`]).
///
/// # Errors
///
/// Returns why, as a sentence, when the text is no report.
pub fn handed(report: &str) -> Result<Vec<Found>, String> {
    found(report, of_stream)
}

/// Reads the report of the scan in which the scanner was handed the stream
/// plain: its lines are the stream's.
///
/// # Errors
///
/// Returns why, as a sentence, when the text is no report.
pub fn plain(report: &str) -> Result<Vec<Found>, String> {
    found(report, |line| line)
}

/// Reads a report: a list, each entry with its rule and the lines that it
/// matched, first and last, each given as the stream's line by `line`.
fn found(report: &str, line: fn(usize) -> usize) -> Result<Vec<Found>, String> {
    let value: Value = json::read(report).map_err(|why| sentence(&why))?;
    let listed = value.as_array().ok_or("It is no list of matches.")?;
    let mut found = Vec::new();
    for entry in listed {
        let rule = entry
            .get("RuleID")
            .and_then(Value::as_str)
            .filter(|rule| !rule.is_empty())
            .ok_or("A match states no `RuleID`.")?;
        let stated = |key: &str| {
            entry
                .get(key)
                .and_then(Value::as_u64)
                .and_then(|stated| usize::try_from(stated).ok())
        };
        let start = stated("StartLine")
            .filter(|start| *start > 0)
            .ok_or("A match states no `StartLine` from 1.")?;
        let end = stated("EndLine")
            .filter(|end| *end >= start)
            .ok_or("A match states no `EndLine` at or after its `StartLine`.")?;
        found.push(Found {
            start: line(start),
            end: line(end),
            rule: rule.to_owned(),
        });
    }
    found.sort();
    found.dedup();
    Ok(found)
}

#[cfg(test)]
mod tests;
