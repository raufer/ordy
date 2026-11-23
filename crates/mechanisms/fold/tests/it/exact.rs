// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a cut gives of one string, read from the crate's statements and written apart from its code: every place is an index into the string's characters.

use importa_fold::{Absent, At, Edge, Keep};

/// Returns `text` cut at an occurrence of `separator`: every place where
/// the separator stands is listed, the first or the last is taken, and a
/// text with no such place gives what `absent` names.
pub(crate) fn cut(text: &str, separator: &str, at: At, keep: Keep, absent: Absent) -> String {
    let characters: Vec<char> = text.chars().collect();
    let sought: Vec<char> = separator.chars().collect();
    let places: Vec<usize> = (0..=characters.len())
        .filter(|&place| {
            characters
                .get(place..)
                .is_some_and(|rest| rest.starts_with(&sought))
        })
        .collect();
    let place = match at {
        At::First => places.first(),
        At::Last => places.last(),
    };
    let Some(&place) = place else {
        return match absent {
            Absent::Whole => text.to_owned(),
            Absent::Empty => String::new(),
        };
    };
    match keep {
        Keep::Before => characters.iter().take(place).collect(),
        Keep::After => characters.iter().skip(place + sought.len()).collect(),
    }
}

/// Returns the characters of `text` from the place `from` to the place
/// `to`: a place past an end is that end, and the empty text where `to`
/// does not stand after `from`.
pub(crate) fn slice(text: &str, from: Edge, to: Edge) -> String {
    let characters: Vec<char> = text.chars().collect();
    let place = |edge: Edge| match edge {
        Edge::Start(count) => count.min(characters.len()),
        Edge::End(count) => characters.len().saturating_sub(count),
    };
    let (start, end) = (place(from), place(to));
    if start >= end {
        return String::new();
    }
    characters.iter().skip(start).take(end - start).collect()
}
