// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words of a next action: a node of the graph written as the selector
//! that names it, and any text made one word that a shell reads as it is
//! written (section 5 of `docs/spec/questions.md`).

/// Returns whether `letter` ends a word of a selector, so that a path or a
/// name that holds it is written in double quotes (8.19 of
/// `docs/spec/selector.md`).
const fn ends(letter: char) -> bool {
    matches!(letter, ' ' | '\t' | '\n' | '\r' | '(' | ')' | ',' | '=')
}

/// Returns `node`, a node as an answer writes it, a path from the top or
/// `ext:` and a package's dotted name, as the selector that names it: `//`
/// and the path, or `ext:` and the name, in double quotes where a letter
/// of it ends a word; nothing where it holds a double quote, which no
/// selector can write, or a control character.
pub(super) fn selector(node: &str) -> Option<String> {
    let (prefix, text) = node.strip_prefix("ext:").map_or_else(
        || ("", format!("//{node}")),
        |name| ("ext:", name.to_owned()),
    );
    if text.contains(['"']) || text.chars().any(char::is_control) {
        return None;
    }
    if text.contains(ends) {
        Some(format!("{prefix}\"{text}\""))
    } else {
        Some(format!("{prefix}{text}"))
    }
}

/// Returns `found`, a node that the program found, written `//` and its
/// path or `ext:` and its name, as the selector that names it, as
/// [`selector`] writes one.
pub(super) fn found(found: &str) -> Option<String> {
    selector(found.strip_prefix("//").unwrap_or(found))
}

/// Returns whether a shell reads `text` as one word, as it is written,
/// with no quote: letters and digits of ASCII, `/`, `.`, `_`, `-` and `:`
/// alone, and not opening with `-`.
fn bare(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('-')
        && text
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "/._-:".contains(letter))
}

/// Returns `text` as one word of a command line that a shell reads as
/// `text`: as it is where it is [`bare`], and else in single quotes, each
/// single quote of it written `'\''`; nothing where it holds a control
/// character, which no line carries as it is.
pub(super) fn shell(text: &str) -> Option<String> {
    if text.chars().any(char::is_control) {
        return None;
    }
    if bare(text) {
        return Some(text.to_owned());
    }
    Some(format!("'{}'", text.replace('\'', r"'\''")))
}

/// Returns whether `set`, a canonical form, is one operand that an
/// operator takes with no parentheses: it holds no space outside double
/// quotes, and so no operator.
pub(super) fn single(set: &str) -> bool {
    set.split('"')
        .step_by(2)
        .all(|outside| !outside.contains(' '))
}

/// Returns `set` as the first operand of an operation, in parentheses
/// where it is no [`single`] operand.
pub(super) fn operand(set: &str) -> String {
    if single(set) {
        set.to_owned()
    } else {
        format!("({set})")
    }
}
