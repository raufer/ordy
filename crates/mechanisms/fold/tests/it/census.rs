// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run drew: each operation that stood in a tree, what each cut and each strategy chose, and how often a result stood at the width or fell past it.

use std::collections::BTreeMap;

use importa_fold::{Absent, At, Keep, Kind, Mark, Value, Width};

/// A result that holds exactly as many known strings as the width.
pub(crate) const AT_THE_WIDTH: &str = "a result of exactly the width's strings";
/// A result that holds a known string of exactly the width's length.
pub(crate) const AT_THE_LENGTH: &str = "a known string of exactly the width's length";
/// A result of known operands that is open with a prefix: the fall past the width.
pub(crate) const TO_A_PREFIX: &str = "known strings to a prefix";
/// A result of known operands that is open with a suffix and no prefix.
pub(crate) const TO_A_SUFFIX: &str = "known strings to a suffix alone";
/// A result of known operands that is anything.
pub(crate) const TO_ANYTHING: &str = "known strings to anything";

/// A text drawn character by character that holds a character of more
/// than one byte.
pub(crate) const A_DRAWN_TEXT_PAST_ASCII: &str = "a text of drawn characters past ASCII";
/// A text of the pool that holds a character of more than one byte.
pub(crate) const A_POOL_TEXT_PAST_ASCII: &str = "a text of the pool past ASCII";
/// A join of kin literals that the tree's own arm drew.
pub(crate) const A_TREE_S_KIN: &str = "a tree's kin";
/// A join of kin literals that a leaf drew.
pub(crate) const A_LEAF_S_KIN: &str = "a leaf's kin";
/// A grid about as large as the width.
pub(crate) const A_GRID: &str = "a grid";

/// A cut at the first occurrence.
pub(crate) const AT_THE_FIRST: &str = "a cut at the first occurrence";
/// A cut at the last occurrence.
pub(crate) const AT_THE_LAST: &str = "a cut at the last occurrence";
/// A cut that keeps the text before the separator.
pub(crate) const KEEPS_BEFORE: &str = "a cut that keeps the text before";
/// A cut that keeps the text after the separator.
pub(crate) const KEEPS_AFTER: &str = "a cut that keeps the text after";
/// A cut whose absent separator gives the whole text.
pub(crate) const GIVES_THE_WHOLE: &str = "a cut whose absent separator gives the whole text";
/// A cut whose absent separator gives the empty text.
pub(crate) const GIVES_THE_EMPTY: &str = "a cut whose absent separator gives the empty text";
/// A separator that holds a character.
pub(crate) const A_SEPARATOR: &str = "a separator that holds a character";
/// A separator one of whose starts, short of the whole, is also its end.
pub(crate) const OVERLAPS_ITSELF: &str = "a separator that overlaps itself";
/// A separator that holds a character of more than one byte.
pub(crate) const A_SEPARATOR_PAST_ASCII: &str = "a separator past ASCII";
/// A cut of an open value.
pub(crate) const OF_AN_OPEN_VALUE: &str = "a cut of an open value";
/// A cut of an open value whose near end holds the separator: its prefix
/// for the first occurrence, its suffix for the last.
pub(crate) const IN_THE_NEAR_END: &str = "a cut within the near end";
/// A cut of an open value whose near end does not hold the separator and
/// ends with a start of it, so that an occurrence may straddle that end.
pub(crate) const STRADDLES: &str = "a separator that may straddle the near end";
/// A cut of an open value whose far end holds the separator and whose near
/// end does not.
pub(crate) const IN_THE_FAR_END: &str = "a cut whose far end alone holds the separator";

/// A mark of one character or more after the start.
pub(crate) const AFTER_THE_START: &str = "a mark after the start";
/// A mark of one character or more before the end.
pub(crate) const BEFORE_THE_END: &str = "a mark before the end";
/// A mark at the start or at the end.
pub(crate) const AT_AN_END: &str = "a mark at an end";
/// A cut between two marks of an open value.
pub(crate) const A_SLICE_OF_AN_OPEN_VALUE: &str = "a cut between two marks of an open value";

/// Counts what a run drew, each count under its name.
#[derive(Debug, Default)]
pub(crate) struct Census(BTreeMap<&'static str, usize>);

impl Census {
    /// Counts one more of `name`.
    pub(crate) fn saw(&mut self, name: &'static str) {
        *self.0.entry(name).or_default() += 1;
    }

    /// Returns how many of `name` were counted.
    pub(crate) fn of(&self, name: &str) -> usize {
        self.0.get(name).copied().unwrap_or(0)
    }

    /// Returns each row of `least` that was counted fewer times than the
    /// row's number, with its count: none where every row is met.
    pub(crate) fn short(&self, least: &[(&'static str, usize)]) -> Vec<(&'static str, usize)> {
        least
            .iter()
            .filter(|(name, least)| self.of(name) < *least)
            .map(|(name, _)| (*name, self.of(name)))
            .collect()
    }

    /// Counts one operation by its name, and what its result says of the
    /// width: that it stands at it, or that known operands fell past it.
    pub(crate) fn operation(
        &mut self,
        name: &'static str,
        operands: &[&Value],
        result: &Value,
        width: Width,
    ) {
        self.saw(name);
        if result.strings().count() == width.strings() {
            self.saw(AT_THE_WIDTH);
        }
        if result
            .strings()
            .any(|text| text.chars().count() == width.length())
        {
            self.saw(AT_THE_LENGTH);
        }
        if operands.iter().any(|operand| open(operand)) {
            return;
        }
        match result.kind() {
            Kind::Open { prefix: "", .. } => self.saw(TO_A_SUFFIX),
            Kind::Open { .. } => self.saw(TO_A_PREFIX),
            Kind::Anything => self.saw(TO_ANYTHING),
            Kind::Nothing | Kind::Exact(_) | Kind::Several(_) => {}
        }
    }

    /// Counts what a cut at a separator chose, and where the separator
    /// stands in the ends of an open value that it cuts.
    pub(crate) fn cut(&mut self, value: &Value, separator: &str, choices: (At, Keep, Absent)) {
        let (at, keep, absent) = choices;
        self.saw(match at {
            At::First => AT_THE_FIRST,
            At::Last => AT_THE_LAST,
        });
        self.saw(match keep {
            Keep::Before => KEEPS_BEFORE,
            Keep::After => KEEPS_AFTER,
        });
        self.saw(match absent {
            Absent::Whole => GIVES_THE_WHOLE,
            Absent::Empty => GIVES_THE_EMPTY,
        });
        if separator.is_empty() {
            return;
        }
        self.saw(A_SEPARATOR);
        if splits(separator).any(|(start, _)| separator.ends_with(start)) {
            self.saw(OVERLAPS_ITSELF);
        }
        if !separator.is_ascii() {
            self.saw(A_SEPARATOR_PAST_ASCII);
        }
        let (prefix, suffix) = match value.kind() {
            Kind::Open { prefix, suffix } => (prefix, suffix),
            Kind::Anything => ("", ""),
            Kind::Nothing | Kind::Exact(_) | Kind::Several(_) => return,
        };
        self.saw(OF_AN_OPEN_VALUE);
        let (near, far, straddles) = match at {
            At::First => (
                prefix,
                suffix,
                splits(separator).any(|(start, _)| prefix.ends_with(start)),
            ),
            At::Last => (
                suffix,
                prefix,
                splits(separator).any(|(_, end)| suffix.starts_with(end)),
            ),
        };
        if near.contains(separator) {
            self.saw(IN_THE_NEAR_END);
        } else if far.contains(separator) {
            self.saw(IN_THE_FAR_END);
        }
        if straddles && !near.contains(separator) {
            self.saw(STRADDLES);
        }
    }

    /// Counts what a cut between two marks chose.
    pub(crate) fn slice(&mut self, value: &Value, from: Mark, to: Mark) {
        for mark in [from, to] {
            self.saw(match mark {
                Mark::Start(0) | Mark::End(0) => AT_AN_END,
                Mark::Start(_) => AFTER_THE_START,
                Mark::End(_) => BEFORE_THE_END,
            });
        }
        if open(value) {
            self.saw(A_SLICE_OF_AN_OPEN_VALUE);
        }
    }
}

/// Returns each way to split `text` in two parts that each hold a character.
fn splits(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.char_indices()
        .skip(1)
        .filter_map(|(at, _)| text.split_at_checked(at))
}

/// Returns whether a value's strings are not known one by one: an open
/// value, or anything.
pub(crate) fn open(value: &Value) -> bool {
    match value.kind() {
        Kind::Open { .. } | Kind::Anything => true,
        Kind::Nothing | Kind::Exact(_) | Kind::Several(_) => false,
    }
}
