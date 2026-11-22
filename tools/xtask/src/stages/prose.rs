// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the stages' messages share: a finding at a file's first line, and
//! names or items joined as a list in prose.

use crate::finding::Finding;

/// Returns a finding at `path`'s first line, for a fact about a whole file.
#[must_use]
pub fn at_file(lint: &str, path: &str, message: &str, fix: &str) -> Finding {
    Finding::new(lint, path, 1, message, fix)
}

/// Returns the names in backticks, joined as a list in prose: `a`, `a and b`,
/// `a, b and c`; "nothing" for none.
#[must_use]
pub fn quoted(names: &[impl AsRef<str>]) -> String {
    let names: Vec<String> = names
        .iter()
        .map(|name| format!("`{}`", name.as_ref()))
        .collect();
    joined(&names)
}

/// Returns the items joined as a list in prose: `a`, `a and b`, `a, b and c`;
/// "nothing" for none.
#[must_use]
pub fn joined(items: &[String]) -> String {
    match items.split_last() {
        None => "nothing".to_owned(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}
