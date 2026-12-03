// SPDX-License-Identifier: MIT OR Apache-2.0
//! An attribute chain on a name that an import binds, as written.

use serde::{Deserialize, Serialize};

use super::place::Place;

/// Holds an attribute chain written whole, `a.b.c`: the outermost of a run
/// of attributes whose innermost value is a plain name, where that name is
/// one that an import of the file binds, wherever the import stands. What
/// the name refers to where the chain is written is not followed: a chain
/// on a name that a function binds for itself is kept when an import binds
/// the name anywhere. A run whose innermost value is no plain name, as
/// `a.b().c` is, holds no chain, and the chain inside it, `a.b`, is kept.
///
/// The facts hold one chain for each text in each innermost enclosure, where
/// the first of them is written: how many times a file writes it there is
/// not kept.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Chain {
    /// The chain, `a.b.c`: the name, then each attribute, joined by dots.
    pub text: String,
    /// Where the first chain of this text in its enclosure starts.
    pub place: Place,
    /// The innermost body or guard that it stands in, by its index among the
    /// facts' enclosures; none at the top level of its module.
    pub within: Option<u32>,
}
