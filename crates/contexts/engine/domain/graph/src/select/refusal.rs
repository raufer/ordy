// SPDX-License-Identifier: MIT OR Apache-2.0
//! Why a text writes no selector, and at which byte (8.5, 8.8, 8.11, 8.13, 8.18, 8.19, 8.22 to 8.24 and 8.29 of `docs/spec/selector.md`).

use std::fmt::{self, Display, Formatter};

use spelling::distance;

/// A refusal of a text that writes no selector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The byte at which the text is refused, counted from 0.
    pub at: usize,
    /// Why.
    pub reason: Reason,
}

/// Where a word stands that is not known there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Before a `(`, where a call stands.
    Call,
    /// After a selector, where an operator stands.
    Operator,
    /// After a `,`, where an option stands.
    Option,
    /// The value of `when`.
    Point,
    /// What follows `kind:`.
    Kind,
    /// Before a `:`.
    Prefix,
}

/// Why a text is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// A selector is missing.
    NoSelector,
    /// The `(` of a call, or of `siblings(self)`, is missing.
    NotOpened,
    /// A `)` is missing.
    NotClosed,
    /// The text goes on after a selector that nothing continues.
    NotEnded,
    /// A double quote is not closed.
    NotUnquoted,
    /// What follows `unit:` or `ext:` is missing.
    NoName,
    /// What follows `ext:` is no dotted name: a part between its dots, or
    /// before or after them, is empty.
    NotDotted,
    /// An option is missing after a `,`.
    NoOption,
    /// The `=` or the value of an option is missing.
    NoValue,
    /// `siblings` is given something other than `self`.
    NotSelf,
    /// A word is not known in its place.
    Unknown {
        /// The place.
        place: Place,
        /// The word.
        word: String,
        /// The word known in that place that is nearest, where one is near.
        nearest: Option<&'static str>,
    },
    /// Two different operators stand side by side.
    Mixed {
        /// The text read with its first operators first, in canonical form.
        left: String,
        /// The text read with its last operator first, in canonical form.
        right: String,
    },
    /// The prefix `tag:`, which is kept for a later version.
    Tag,
    /// The prefix `changed:`, which is kept for a later version.
    Changed,
    /// A call is given an option that it does not take.
    NotTaken {
        /// The option.
        option: &'static str,
        /// The call.
        call: &'static str,
    },
    /// An option is given again.
    Again {
        /// The option.
        option: &'static str,
    },
    /// A path climbs above the codebase's top.
    Climbs,
    /// A path is read from a home that climbs above the codebase's top.
    HomeClimbs,
    /// A path begins with one `/`.
    OneSlash,
    /// A `..` of a path would take away a part that holds `*`.
    UpFromAGlob,
    /// Parentheses and calls stand within each other too deep.
    TooDeep,
}

impl Reason {
    /// Returns the refusal for this reason at the byte `at`.
    pub(super) const fn at(self, at: usize) -> Refusal {
        Refusal { at, reason: self }
    }

    /// Returns the reason that `word` is not known in `place`.
    pub(super) fn unknown(place: Place, word: &str) -> Self {
        Self::Unknown {
            place,
            word: word.to_owned(),
            nearest: place.nearest(word),
        }
    }
}

impl Place {
    /// Returns the words known in the place, in the order of the page.
    #[must_use]
    pub const fn known(self) -> &'static [&'static str] {
        match self {
            Self::Call => &[
                "reach",
                "dependents",
                "imports",
                "importers",
                "units",
                "files",
                "siblings",
            ],
            Self::Operator => &["union", "intersect", "except"],
            Self::Option => &["when", "avoiding"],
            Self::Point => &["at-import", "loaded", "mentioned"],
            Self::Kind => &["source", "test"],
            Self::Prefix => &["unit", "ext", "kind", "missing"],
        }
    }

    /// Returns the word known in the place that is nearest to `word` by the
    /// distance of `spelling`, and where several are as near, the first of
    /// them in the order of [`Place::known`]; none where each is further
    /// from `word` than a third of `word`'s characters, rounded up. The page
    /// promises no measure (8.23 of `docs/spec/selector.md`): this is the
    /// engine's.
    fn nearest(self, word: &str) -> Option<&'static str> {
        let near = word.chars().count().div_ceil(3);
        self.known()
            .iter()
            .map(|&known| (distance(word, known), known))
            .filter(|(far, _)| *far <= near)
            .min_by_key(|(far, _)| *far)
            .map(|(_, known)| known)
    }

    /// Returns what the place is, after `no`.
    const fn what(self) -> &'static str {
        match self {
            Self::Call => "call",
            Self::Operator => "operator",
            Self::Option => "option",
            Self::Point => "point",
            Self::Kind => "kind",
            Self::Prefix => "prefix",
        }
    }
}

impl Display for Refusal {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "The selector is refused at its byte {}: {}",
            self.at, self.reason
        )
    }
}

impl std::error::Error for Refusal {}

impl Display for Reason {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Unknown {
                place,
                word,
                nearest,
            } => return unknown(formatter, *place, word, *nearest),
            Self::Mixed { left, right } => {
                return write!(
                    formatter,
                    "two different operators stand side by side. Write `{left}` or `{right}`."
                );
            }
            Self::NotTaken { option, call } => {
                return write!(
                    formatter,
                    "`{call}` takes no option `{option}`. Leave it out, or use a call that takes it."
                );
            }
            Self::Again { option } => {
                return write!(
                    formatter,
                    "the option `{option}` is given again. Give each option of a call once."
                );
            }
            Self::NoSelector => {
                "a selector is missing. Write a path, a unit, a kind, an external package, a call or a selector in parentheses."
            }
            Self::NotOpened => "a `(` is missing. Write the call with its parentheses.",
            Self::NotClosed => "a `)` is missing. Close each `(` that is opened.",
            Self::NotEnded => {
                "the text goes on after the selector. Write `union`, `intersect` or `except` before another selector, or leave the rest out."
            }
            Self::NotUnquoted => {
                "a double quote is not closed. Close it: no path or name holds a double quote."
            }
            Self::NoName => {
                "a name is missing. Write it against its prefix, with no space between the two."
            }
            Self::NotDotted => {
                "what follows `ext:` is no dotted name: one of its parts is empty. Write the package's parts with one dot between each two."
            }
            Self::NoOption => "an option is missing. Write it after the `,`, or leave the `,` out.",
            Self::NoValue => "an option has no value. Write `=` and the value after its key.",
            Self::NotSelf => {
                "`siblings` is given something other than `self`. Write `siblings(self)`."
            }
            Self::Tag => {
                "this version does not read `tag:`. Name the units by `unit:`, or the files by their paths."
            }
            Self::Changed => {
                "this version does not read `changed:`. Name the files that changed by their paths."
            }
            Self::Climbs => {
                "a path climbs above the codebase's top. Write a path of the codebase, from its top with `//`."
            }
            Self::HomeClimbs => {
                "a path is read from a home that climbs above the codebase's top. Read the selector from a folder of the codebase, or write the path from its top with `//`."
            }
            Self::OneSlash => {
                "a path begins with one `/`. Write a path from the codebase's top with `//`, or one from the selector's home with no `/`."
            }
            Self::UpFromAGlob => {
                "a `..` stands after a part that holds `*`. Write the path without the part and the `..`."
            }
            Self::TooDeep => {
                "parentheses and calls stand within each other 65 deep. Write the selector with 64 at most."
            }
        };
        formatter.write_str(text)
    }
}

/// Writes that `word` is not known in `place`, with the nearest word known
/// there or with all of them.
fn unknown(
    formatter: &mut Formatter<'_>,
    place: Place,
    word: &str,
    nearest: Option<&str>,
) -> fmt::Result {
    write!(formatter, "`{word}` is no {} of a selector. ", place.what())?;
    if let Some(nearest) = nearest {
        return write!(formatter, "Write `{nearest}`, the nearest.");
    }
    formatter.write_str("Write one of ")?;
    for (place, known) in place.known().iter().enumerate() {
        let between = if place == 0 { "" } else { ", " };
        write!(formatter, "{between}`{known}`")?;
    }
    formatter.write_str(".")
}
