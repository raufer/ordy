// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-005`: a guide's prose holds no calendar date, no to-do mark and no
//! promise of what is to come, so that a guide says what holds now.
//!
//! The prose is the text of each block as it renders ([`blocks`]), a skill's
//! front matter too: never a code block, and never a code span, which is
//! where a guide names a form in order to refuse it. Three forms are
//! refused, each read word by word, a word being a run of ASCII letters,
//! digits and `_`:
//!
//! - a calendar date. In digits: three numbers joined by the same `-`, `/`
//!   or `.`, one of four digits at either end, the other two a month, 1 to
//!   12, and a day, 1 to 31, in the order year, month, day when the year
//!   comes first; nothing joined to it by one of those marks. With a month's
//!   name: an English month, in full or as its first three letters, with a
//!   capital, beside a day, 1 to 31, before or after it, or a year of four
//!   digits after it;
//! - a to-do mark: `TODO`, `FIXME` or `XXX`, in capitals, as a word;
//! - a promise: "coming soon", "not yet implemented" or "will be added", in
//!   any case, its words parted by white space alone.
//!
//! A version, a number that is no date, a year alone and a month alone are
//! none of these.

use crate::finding::Finding;
use crate::stages::guides::markdown::blocks::{self, Block, Kind};
use crate::stages::guides::roster::Guide;

/// The lint's id.
pub const ID: &str = "GUIDE-005";

/// The months, each in full, then as its first three letters.
const MONTHS: [&str; 23] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
    "Jan",
    "Feb",
    "Mar",
    "Apr",
    "Jun",
    "Jul",
    "Aug",
    "Sep",
    "Oct",
    "Nov",
    "Dec",
];

/// The to-do marks.
const MARKS: [&str; 3] = ["TODO", "FIXME", "XXX"];

/// The promises of what is to come, each word in small letters.
const PROMISES: [&[&str]; 3] = [
    &["coming", "soon"],
    &["not", "yet", "implemented"],
    &["will", "be", "added"],
];

/// The marks that join the numbers of a date in digits.
const JOINS: [&str; 3] = ["-", "/", "."];

/// Names a form that a guide's prose does not hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// A calendar date.
    Date,
    /// A to-do mark.
    Mark,
    /// A promise of what is to come.
    Promise,
}

/// Holds one word of a text, and what stands between it and the next.
struct Word<'t> {
    /// Where it starts.
    at: usize,
    /// The word.
    text: &'t str,
    /// What stands between the word before it and it.
    before: &'t str,
    /// What stands between it and the next word, or the text's end.
    after: &'t str,
}

/// Returns `GUIDE-005`'s findings in one guide.
#[must_use]
pub fn findings(guide: &Guide) -> Vec<Finding> {
    let mut found = Vec::new();
    for block in blocks::read(&guide.text, guide.options()) {
        if block.kind == Kind::Code {
            continue;
        }
        found.extend(
            refused(&block.text)
                .into_iter()
                .map(|(at, form, written)| finding(&guide.path, &block, at, form, &written)),
        );
    }
    found
}

/// The finding of one refused form, written as `written` at byte `at` of
/// `block`.
fn finding(path: &str, block: &Block, at: usize, form: Form, written: &str) -> Finding {
    let (what, fix) = match form {
        Form::Date => (
            format!("the calendar date `{written}`, and a guide says what holds now, not when"),
            "Remove the date, and say what holds now: when a thing happened belongs to its commit's message",
        ),
        Form::Mark => (
            format!(
                "the to-do mark `{written}`, and a guide says what holds now, not what is left to do"
            ),
            "Do what the mark asks, or open an issue for it, and remove the mark",
        ),
        Form::Promise => (
            format!(
                "\"{written}\", a promise, and a guide says what holds now, not what is to come"
            ),
            "Say what holds now, and open an issue for what is owed",
        ),
    };
    Finding::new(
        ID,
        path,
        block.line_at(at),
        &format!("The prose holds {what}"),
        fix,
    )
}

/// Returns each refused form in `text`, in order: where it starts, which
/// form it is, and how it is written.
#[must_use]
pub fn refused(text: &str) -> Vec<(usize, Form, String)> {
    let words = words(text);
    let mut found = Vec::new();
    let mut skip = 0;
    for (index, word) in words.iter().enumerate() {
        if index < skip {
            continue;
        }
        let rest = words.get(index..).unwrap_or_default();
        let hit = digits(rest)
            .map(|count| (count, Form::Date))
            .or_else(|| named(rest).map(|count| (count, Form::Date)))
            .or_else(|| MARKS.contains(&word.text).then_some((1, Form::Mark)))
            .or_else(|| promised(rest).map(|count| (count, Form::Promise)));
        if let Some((count, form)) = hit {
            let last = rest.get(count.saturating_sub(1)).unwrap_or(word);
            let written = text
                .get(word.at..last.at + last.text.len())
                .unwrap_or_default();
            found.push((word.at, form, written.to_owned()));
            skip = index + count;
        }
    }
    found
}

/// The words of `text`, each with what stands around it.
fn words(text: &str) -> Vec<Word<'_>> {
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for (at, character) in text.char_indices().chain([(text.len(), ' ')]) {
        let inside = character.is_ascii_alphanumeric() || character == '_';
        match (inside, start) {
            (true, None) => start = Some(at),
            (false, Some(from)) => {
                spans.push((from, at));
                start = None;
            }
            (true, Some(_)) | (false, None) => {}
        }
    }
    spans
        .iter()
        .enumerate()
        .map(|(index, (from, to))| {
            let previous = index
                .checked_sub(1)
                .and_then(|before| spans.get(before))
                .map_or(0, |(_, end)| *end);
            let next = spans.get(index + 1).map_or(text.len(), |(next, _)| *next);
            Word {
                at: *from,
                text: text.get(*from..*to).unwrap_or_default(),
                before: text.get(previous..*from).unwrap_or_default(),
                after: text.get(*to..next).unwrap_or_default(),
            }
        })
        .collect()
}

/// The number that `word` is, when it is all digits, with how many digits.
fn number(word: &str) -> Option<(u32, usize)> {
    let all = !word.is_empty() && word.chars().all(|c| c.is_ascii_digit());
    all.then(|| word.parse().ok().map(|value| (value, word.len())))
        .flatten()
}

/// How many words a date in digits takes at the start of `words`: three,
/// when they are a year, a month and a day joined by one mark, and nothing
/// is joined to them by such a mark.
fn digits(words: &[Word<'_>]) -> Option<usize> {
    let [first, second, third, ..] = words else {
        return None;
    };
    let joined = JOINS
        .iter()
        .any(|join| first.after == *join && second.after == *join);
    if !joined {
        return None;
    }
    let (a, b, c) = (
        number(first.text)?,
        number(second.text)?,
        number(third.text)?,
    );
    let short = |(_, length): (u32, usize)| length <= 2;
    let month = |(value, _): (u32, usize)| (1..=12).contains(&value);
    let day = |(value, _): (u32, usize)| (1..=31).contains(&value);
    let year_first = a.1 == 4 && short(b) && short(c) && month(b) && day(c);
    let year_last =
        c.1 == 4 && short(a) && short(b) && ((day(a) && month(b)) || (month(a) && day(b)));
    let joined_before = JOINS.iter().any(|mark| first.before.ends_with(mark));
    let joined_after = words.len() > 3 && JOINS.contains(&third.after);
    ((year_first || year_last) && !joined_before && !joined_after).then_some(3)
}

/// The day that `word` is: one or two digits, 1 to 31, with `st`, `nd`,
/// `rd` or `th` after them or nothing.
fn day(word: &str) -> bool {
    let digits = word.trim_end_matches(|c: char| c.is_ascii_lowercase());
    let suffix = word.get(digits.len()..).unwrap_or_default();
    ["", "st", "nd", "rd", "th"].contains(&suffix)
        && number(digits).is_some_and(|(value, length)| length <= 2 && (1..=31).contains(&value))
}

/// How many words a date with a month's name takes at the start of `words`:
/// two, when they are a day and a month, a month and a day, or a month and a
/// year of four digits, parted by white space, with at most a `.` or a `,`
/// after the month.
fn named(words: &[Word<'_>]) -> Option<usize> {
    let [first, second, ..] = words else {
        return None;
    };
    let spaces = |between: &str| !between.is_empty() && between.chars().all(char::is_whitespace);
    let month = |word: &Word<'_>| MONTHS.contains(&word.text);
    // A number that a mark joins to another number is part of something else.
    let apart = |between: &str| !between.ends_with(['.', ',', '-', '/', ':']);
    let ends = |word: &Word<'_>, index: usize| {
        let joined = word.after.len() == 1
            && word.after.starts_with(['.', ',', '-', '/', ':'])
            && words
                .get(index + 1)
                .is_some_and(|next| number(next.text).is_some());
        !joined
    };
    if day(first.text) && apart(first.before) && spaces(first.after) && month(second) {
        return Some(2);
    }
    let after_month = first.after.strip_prefix(['.', ',']).unwrap_or(first.after);
    let year = number(second.text).is_some_and(|(_, length)| length == 4);
    (month(first) && spaces(after_month) && (day(second.text) || year) && ends(second, 1))
        .then_some(2)
}

/// How many words a promise takes at the start of `words`: all of its own,
/// in any case, parted by white space alone.
fn promised(words: &[Word<'_>]) -> Option<usize> {
    PROMISES
        .iter()
        .find(|promise| {
            promise.len() <= words.len()
                && promise
                    .iter()
                    .zip(words)
                    .enumerate()
                    .all(|(index, (wanted, word))| {
                        word.text.eq_ignore_ascii_case(wanted)
                            && (index + 1 == promise.len()
                                || (!word.after.is_empty()
                                    && word.after.chars().all(char::is_whitespace)))
                    })
        })
        .map(|promise| promise.len())
}

#[cfg(test)]
mod tests;
