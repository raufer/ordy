// SPDX-License-Identifier: MIT OR Apache-2.0
//! A dotted name: whether each of its parts holds a character, its parent and its first part, and how an import root and a missing import's name are made.

/// Returns whether `name` is one or more parts joined by dots, none of
/// them empty: so not the empty name, not one that opens or ends with a
/// dot, and not one that holds two dots in a row.
pub(crate) fn is_dotted(name: &str) -> bool {
    name.split('.').all(|part| !part.is_empty())
}

/// Returns the parent of the dotted `name`, the name less its last part;
/// none for a name of one part.
pub(crate) fn parent(name: &str) -> Option<&str> {
    name.rsplit_once('.').map(|(parent, _)| parent)
}

/// Returns whether `root` is one part: not empty, and with no dot.
pub(crate) fn is_one_part(root: &str) -> bool {
    !root.is_empty() && !root.contains('.')
}

/// Returns `name` less its leading dots, and whether it had any: a name
/// with leading dots is a relative name kept as it is written.
pub(crate) fn after_dots(name: &str) -> (&str, bool) {
    let rest = name.trim_start_matches('.');
    (rest, rest.len() != name.len())
}

/// Returns whether a missing import's `name` is well made: a dotted name
/// from the top; or dots, alone or before a dotted name.
pub(crate) fn is_missing_name(name: &str) -> bool {
    let (rest, relative) = after_dots(name);
    is_dotted(rest) || (relative && rest.is_empty())
}

/// Returns the first part of the dotted `name`.
pub(crate) fn first_part(name: &str) -> &str {
    name.split('.').next().unwrap_or_default()
}
