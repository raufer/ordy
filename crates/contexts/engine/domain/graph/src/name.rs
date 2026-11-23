// SPDX-License-Identifier: MIT OR Apache-2.0
//! A dotted name, and whether each of its parts holds a character.

/// Returns whether `name` is one or more parts joined by dots, none of
/// them empty: so not the empty name, not one that opens or ends with a
/// dot, and not one that holds two dots in a row.
pub(crate) fn is_dotted(name: &str) -> bool {
    name.split('.').all(|part| !part.is_empty())
}
