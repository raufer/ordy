// SPDX-License-Identifier: MIT OR Apache-2.0
//! The path of a call of `gh api`: what it leads to, and what its query
//! part asks.
//!
//! What follows `#` is no part of the path. What follows the first `?` is
//! its query part, which `gh` sends as it is written and the far side reads
//! as it reads a field: its parameters are cut at `&` and at `;`, each a
//! key and a value around its first `=`, with `+` read as a blank
//! ([`asked`]). In the path and in a parameter an escape of a character,
//! `%6D`, is read as the character. In the path, capitals are read as small
//! letters, `..` as a step back, and a part that holds a placeholder which
//! `gh` fills, in either of its two forms, as any part ([`filled`]).

/// Names what a path of the API leads to, where the guard judges it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Target {
    /// The merge of a pull request, at once or in the background.
    Merge,
    /// The dismissals of one review.
    Dismissals,
    /// The reviews of a pull request, or the events of one review.
    Reviews,
    /// `graphql`: queries and mutations.
    Graphql,
}

/// The names that `gh` fills in a path from the repository of the folder at
/// hand, each written in braces, `{owner}`, or after a colon, `:owner`.
const FILLED: [&str; 3] = ["owner", "repo", "branch"];

/// Whether the part of a path, in small letters, holds a placeholder that
/// `gh` fills: one of [`FILLED`] in braces, or after a colon where no
/// letter, digit or `_` follows the name.
fn filled(part: &str) -> bool {
    FILLED.iter().any(|name| {
        let colon = format!(":{name}");
        let after_colon = part.match_indices(&colon).any(|(at, found)| {
            let rest = part.get(at + found.len()..).unwrap_or_default();
            !rest.starts_with(|next: char| next.is_ascii_alphanumeric() || next == '_')
        });
        after_colon || part.contains(&format!("{{{name}}}"))
    })
}

/// Returns what the path `word` may lead to, by its last parts. A part `.`
/// is passed over and a part `..` takes the part before it away; the last
/// part is read up to its first `.`, since the guard cannot tell how the
/// far side reads either; and a part that holds a placeholder may be any
/// part. `graphql` is the whole path, or the last part of an address.
pub(super) fn targets(word: &str) -> Vec<Target> {
    let path = word.split(['?', '#']).next().unwrap_or(word);
    let plain = unescaped(path).to_ascii_lowercase();
    let mut parts: Vec<&str> = Vec::new();
    for part in plain.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()),
            part => parts.push(part),
        }
    }
    if let Some(last) = parts.last_mut() {
        *last = last.split('.').next().unwrap_or(last);
    }
    let from_end = |back: usize| parts.len().checked_sub(back).and_then(|at| parts.get(at));
    let is = |back: usize, wanted: &str| {
        from_end(back).is_some_and(|part| *part == wanted || filled(part))
    };
    let review = is(5, "pulls") && is(3, "reviews");
    let address = parts.first().is_some_and(|scheme| scheme.ends_with(':'));
    let mut found = Vec::new();
    if is(3, "pulls") && (is(1, "merge") || is(1, "merge-async")) {
        found.push(Target::Merge);
    }
    if review && is(1, "dismissals") {
        found.push(Target::Dismissals);
    }
    if (is(3, "pulls") && is(1, "reviews")) || (review && is(1, "events")) {
        found.push(Target::Reviews);
    }
    if parts.last() == Some(&"graphql") && (parts.len() == 1 || address) {
        found.push(Target::Graphql);
    }
    found
}

/// Returns each parameter that the query part of the path `word` holds, in
/// order: its key and its value, each with its escapes read.
pub(super) fn asked(word: &str) -> Vec<(String, String)> {
    let whole = word.split('#').next().unwrap_or(word);
    let Some((_, query)) = whole.split_once('?') else {
        return Vec::new();
    };
    let plain = |text: &str| unescaped(&text.replace('+', " "));
    query
        .split(['&', ';'])
        .filter(|parameter| !parameter.is_empty())
        .map(|parameter| {
            let (key, value) = parameter.split_once('=').unwrap_or((parameter, ""));
            (plain(key), plain(value))
        })
        .collect()
}

/// Returns `text` with each escape, `%` and two hexadecimal digits, read as
/// the character of that number.
fn unescaped(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('%') {
        plain.push_str(before);
        let escaped = after
            .get(..2)
            .and_then(|digits| u8::from_str_radix(digits, 16).ok());
        if let Some(byte) = escaped {
            plain.push(char::from(byte));
            rest = after.get(2..).unwrap_or_default();
        } else {
            plain.push('%');
            rest = after;
        }
    }
    plain.push_str(rest);
    plain
}
