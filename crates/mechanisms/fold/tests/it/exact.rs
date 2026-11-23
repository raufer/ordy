// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a cut gives of one string, read from the crate's statements and written apart from its code: every count is an index into the string's characters.

use importa_fold::{Absent, At, Keep, Mark};

/// Returns `text` cut at an occurrence of `separator`: every index at
/// which the separator stands is listed, the first or the last is taken,
/// and a text with no such index gives what `absent` names.
pub(crate) fn cut(text: &str, separator: &str, at: At, keep: Keep, absent: Absent) -> String {
    let characters: Vec<char> = text.chars().collect();
    let sought: Vec<char> = separator.chars().collect();
    let stands: Vec<usize> = (0..=characters.len())
        .filter(|&index| {
            characters
                .get(index..)
                .is_some_and(|rest| rest.starts_with(&sought))
        })
        .collect();
    let index = match at {
        At::First => stands.first(),
        At::Last => stands.last(),
    };
    let Some(&index) = index else {
        return match absent {
            Absent::Whole => text.to_owned(),
            Absent::Empty => String::new(),
        };
    };
    match keep {
        Keep::Before => characters.iter().take(index).collect(),
        Keep::After => characters.iter().skip(index + sought.len()).collect(),
    }
}

/// Returns the characters of `text` from the mark `from` to the mark `to`:
/// a mark past an end is that end, and the empty text where `to` does not
/// stand after `from`.
pub(crate) fn slice(text: &str, from: Mark, to: Mark) -> String {
    let characters: Vec<char> = text.chars().collect();
    let index = |mark: Mark| match mark {
        Mark::Start(count) => count.min(characters.len()),
        Mark::End(count) => characters.len().saturating_sub(count),
    };
    let (start, end) = (index(from), index(to));
    if start >= end {
        return String::new();
    }
    characters.iter().skip(start).take(end - start).collect()
}
