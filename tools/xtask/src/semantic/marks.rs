// SPDX-License-Identifier: MIT OR Apache-2.0
//! The dismissals: `// perch: ignore[ID] -- why` above a unit in Rust, the
//! same after `#` in Python.
//!
//! A dismissal is a comment line of its own, read from the file's text. It
//! stands directly above its unit: nothing is between the two but comment
//! lines and attributes, each on one line ([`above`]). So a dismissal
//! reaches one unit alone, and never past a blank line, a line of code or
//! the body of the unit before. A dismissal of a rule that is asked of
//! whole files stands among the comment lines that open the file
//! ([`opening`]).
//!
//! The reason is what follows ` -- `. A dismissal without one dismisses
//! nothing; [`super::dismiss`] says what each becomes, and reads every one
//! that a file holds ([`all`]).
//!
//! The lines are read as text: a line of a string that reads as a comment
//! line is taken for one, until the reader of syntax says which lines are
//! comments.

/// What opens a dismissal, after the comment's own sign.
const OPENS: &str = "perch: ignore[";

/// Holds one dismissal, as its line states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The id of the rule it dismisses.
    pub rule: String,
    /// Why, when it says.
    pub reason: Option<String>,
    /// Its line, counted from 1.
    pub line: u32,
}

/// Returns the dismissal that `line` states, if it is one.
fn mark(line: &str, number: u32) -> Option<Mark> {
    let comment = line.trim_start();
    if !(comment.starts_with("//") || comment.starts_with('#')) {
        return None;
    }
    let said = comment.trim_start_matches(['/', '#', '!']).trim_start();
    let (rule, rest) = said.strip_prefix(OPENS)?.split_once(']')?;
    let reason = rest
        .trim_start()
        .strip_prefix("--")
        .map(str::trim)
        .filter(|reason| !reason.is_empty());
    Some(Mark {
        rule: rule.trim().to_owned(),
        reason: reason.map(str::to_owned),
        line: number,
    })
}

/// Whether `line` may stand between a dismissal and its unit: a comment
/// line, or an attribute or a decorator that opens the line.
fn heads(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("//") || line.starts_with('#') || line.starts_with('@')
}

/// Returns the dismissals that stand directly above the unit at `line` of
/// `text`: those of the unbroken run of comment lines and attributes that
/// ends on the line before the unit's own. A unit that is placed at its
/// first attribute is read alike: the run is followed down to the unit's
/// own line first.
#[must_use]
pub fn above(text: &str, line: u32) -> Vec<Mark> {
    let lines: Vec<&str> = text.lines().collect();
    let at = usize::try_from(line.saturating_sub(1)).unwrap_or(usize::MAX);
    let own = lines
        .iter()
        .enumerate()
        .skip(at)
        .find(|(_, line)| !heads(line))
        .map_or(lines.len(), |(index, _)| index);
    let mut marks: Vec<Mark> = lines
        .iter()
        .enumerate()
        .take(own)
        .rev()
        .take_while(|(_, line)| heads(line))
        .filter_map(|(index, line)| mark(line, numbered(index)))
        .collect();
    marks.reverse();
    marks
}

/// Returns the dismissals among the comment lines that open `text`: those
/// before its first line that is no comment.
#[must_use]
pub fn opening(text: &str) -> Vec<Mark> {
    text.lines()
        .enumerate()
        .take_while(|(_, line)| heads(line))
        .filter_map(|(index, line)| mark(line, numbered(index)))
        .collect()
}

/// Returns every dismissal of `text`, wherever it stands.
#[must_use]
pub fn all(text: &str) -> Vec<Mark> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| mark(line, numbered(index)))
        .collect()
}

/// The number of the line at `index`, counted from 1.
fn numbered(index: usize) -> u32 {
    u32::try_from(index + 1).unwrap_or(u32::MAX)
}

/// Returns the comment sign of the file at `path`: `#` for Python, `//`
/// for any other.
#[must_use]
pub fn sign(path: &str) -> &'static str {
    if std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "py")
    {
        "#"
    } else {
        "//"
    }
}

#[cfg(test)]
mod tests;
