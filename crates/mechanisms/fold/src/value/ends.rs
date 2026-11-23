// SPDX-License-Identifier: MIT OR Apache-2.0
//! The start and the end that texts share, and a text's first and last characters: every count is of characters, never of bytes.

/// Returns how many characters `text` holds.
pub(crate) fn length(text: &str) -> usize {
    text.chars().count()
}

/// Returns the first `count` characters of `text`, or all of it where it
/// holds fewer.
pub(crate) fn first(text: &str, count: usize) -> &str {
    let end = text
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(at, _)| at);
    text.get(..end).unwrap_or(text)
}

/// Returns `text` without its first `count` characters: the empty text
/// where it holds no more.
pub(crate) fn skip(text: &str, count: usize) -> &str {
    let start = text
        .char_indices()
        .nth(count)
        .map_or(text.len(), |(at, _)| at);
    text.get(start..).unwrap_or("")
}

/// Returns the last `count` characters of `text`, or all of it where it
/// holds fewer.
pub(crate) fn last(text: &str, count: usize) -> &str {
    skip(text, length(text).saturating_sub(count))
}

/// Returns `text` with its characters in the opposite order.
pub(crate) fn mirrored(text: &str) -> String {
    text.chars().rev().collect()
}

/// Returns the longest start that every text shares: the empty text where
/// they share none, or where there is no text.
pub(crate) fn shared_start<'a>(texts: impl IntoIterator<Item = &'a str>) -> &'a str {
    let mut texts = texts.into_iter();
    let Some(one) = texts.next() else {
        return "";
    };
    texts.fold(one, |shared, text| {
        let same = shared
            .chars()
            .zip(text.chars())
            .take_while(|(a, b)| a == b)
            .count();
        first(shared, same)
    })
}

/// Returns the longest end that every text shares: the empty text where
/// they share none, or where there is no text.
pub(crate) fn shared_end<'a>(texts: impl IntoIterator<Item = &'a str>) -> &'a str {
    let mut texts = texts.into_iter();
    let Some(one) = texts.next() else {
        return "";
    };
    texts.fold(one, |shared, text| {
        let same = shared
            .chars()
            .rev()
            .zip(text.chars().rev())
            .take_while(|(a, b)| a == b)
            .count();
        last(shared, same)
    })
}
