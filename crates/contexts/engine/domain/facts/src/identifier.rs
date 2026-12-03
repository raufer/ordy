// SPDX-License-Identifier: MIT OR Apache-2.0
//! A name as Python reads one: the one home of the rule, which the reading
//! of a file's strings and the linking of a dotted name each take.

/// Returns whether `text` is an identifier of Python: its first character
/// is `_` or one that may start an identifier by Unicode's rule,
/// `XID_Start`, and each other is one that may continue one,
/// `XID_Continue`, by the table, `unicode-ident`, that Ruff's parser reads
/// names with. The text is taken as it is written: no normalisation is
/// done, so two spellings that Python reads as one name are two here. A
/// keyword is an identifier by this rule; whoever must refuse one, as a
/// part of a dotted name that an import statement writes, refuses it in a
/// second step.
///
/// # Examples
///
/// ```
/// assert!(ordy_facts::identifier("_privé"));
/// assert!(ordy_facts::identifier("class"));
/// assert!(!ordy_facts::identifier("2fa"));
/// assert!(!ordy_facts::identifier(""));
/// ```
#[must_use]
pub fn identifier(text: &str) -> bool {
    let mut characters = text.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || unicode_ident::is_xid_start(first))
        && characters.all(unicode_ident::is_xid_continue)
}
