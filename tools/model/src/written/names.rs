// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's module name, read from its path and the roots, and its package (1.8 to 1.10 and 2.23 of `docs/spec/graph.md`).

use super::codebase::TOP;

/// The keywords of Python, which no import statement can write as a part
/// of a dotted name.
const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// Returns the path of `file` from `root`, or `None` where the root does
/// not hold it.
pub(super) fn under<'f>(root: &str, file: &'f str) -> Option<&'f str> {
    if root == TOP {
        Some(file)
    } else {
        file.strip_prefix(root)?.strip_prefix('/')
    }
}

/// Returns whether an import statement can write `part`: an identifier of
/// Python, a letter or `_` and then letters, digits and `_`, that is no
/// keyword (1.9).
fn writable(part: &str) -> bool {
    let mut characters = part.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || first.is_alphabetic())
        && characters.all(|character| character == '_' || character.is_alphanumeric())
        && !KEYWORDS.contains(&part)
}

/// Returns the parts of the module name of `file`, and whether the file is
/// an `__init__.py`, under the deepest of `roots` that holds it
/// (1.8 to 1.10); `None` where it has no module name.
fn parts<'f>(file: &'f str, roots: &[String]) -> Option<(Vec<&'f str>, bool)> {
    let path = roots
        .iter()
        .filter_map(|root| under(root, file))
        .min_by_key(|path| path.len())?;
    let stem = path.strip_suffix(".py")?;
    let mut parts: Vec<&str> = stem.split('/').collect();
    let init = parts.last() == Some(&"__init__");
    if init {
        parts.pop();
    }
    (!parts.is_empty() && parts.iter().all(|part| writable(part))).then_some((parts, init))
}

/// Returns the module name of `file` under `roots`: its path from the
/// deepest root that holds it, its ending `.py` dropped, its parts joined
/// by dots, an `__init__` naming its folder (1.8, 1.10); and
/// `None` where it has none (1.9): where no root holds it, where its ending
/// is another, where a part is one that no import statement can write, and
/// for an `__init__` that stands in its root.
#[must_use]
pub fn module_name(file: &str, roots: &[String]) -> Option<String> {
    parts(file, roots).map(|(parts, _)| parts.join("."))
}

/// Returns the package of `file` under `roots`, which a relative name is
/// read from (2.23): its module name where it is an `__init__`, and that
/// name less its last part otherwise; `None` where it has no module name,
/// or stands directly under its root.
#[must_use]
pub fn package(file: &str, roots: &[String]) -> Option<String> {
    let (mut parts, init) = parts(file, roots)?;
    if !init {
        parts.pop();
    }
    (!parts.is_empty()).then(|| parts.join("."))
}
