// SPDX-License-Identifier: MIT OR Apache-2.0
//! A string literal that reads as a dotted name, as written.

use serde::{Deserialize, Serialize};

use super::place::Place;

/// Holds a string literal whose value reads as a dotted name: two parts or
/// more, joined by dots, each an identifier as Python's grammar admits one.
/// A literal is a `str` literal whole, its implicit concatenation joined into
/// one value; a bytes literal is none, and so is a part of an f-string or of
/// a t-string, whose string is computed and is read with what computes it.
/// A literal of one part is none either: it names a module only where a call
/// imports by it.
///
/// The facts hold one literal for each text in each innermost enclosure,
/// where the first of them is written: how many times a file writes it
/// there is not kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Literal {
    /// The literal's value, `a.b.c`.
    pub text: String,
    /// Where the first literal of this text in its enclosure starts.
    pub place: Place,
    /// The innermost body or guard that it stands in, by its index among the
    /// facts' enclosures; none at the top level of its module.
    pub within: Option<u32>,
}
