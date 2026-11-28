// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's name under a root, its module name and its package (1.8 to 1.11 and 2.23 of `docs/spec/graph.md`).

use super::codebase::TOP;
use super::walk::Lookups;

/// The keywords of Python, which no import statement can write as a part
/// of a dotted name.
const KEYWORDS: [&str; 35] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

/// Returns whether an import statement can write `part` (1.9): its first
/// character is `_` or one that may start an identifier by Unicode's
/// rule, `XID_Start`; each other is one that may continue an identifier,
/// `XID_Continue`; and it is no keyword. The part is taken as it is
/// written: no normalisation is done, so two spellings that Python reads
/// as one name are two parts here.
pub(super) fn writable(part: &str) -> bool {
    let mut characters = part.chars();
    characters
        .next()
        .is_some_and(|first| first == '_' || unicode_ident::is_xid_start(first))
        && characters.all(unicode_ident::is_xid_continue)
        && !KEYWORDS.contains(&part)
}

/// Returns the path of `file` from `root`; none where the root does not
/// hold it: a root holds the files under its folder, and no file of a
/// folder whose name its own name only opens.
fn under<'file>(root: &str, file: &'file str) -> Option<&'file str> {
    if root == TOP {
        Some(file)
    } else {
        file.strip_prefix(root)?.strip_prefix('/')
    }
}

/// Returns the parts of the name of the file at `path` from a root, and
/// whether the file is an `__init__.py` (1.8); none where it has no name
/// under that root (1.9).
fn name_at(path: &str) -> Option<(Vec<&str>, bool)> {
    let stem = path.strip_suffix(".py")?;
    let mut parts: Vec<&str> = stem.split('/').collect();
    let init = parts.last() == Some(&"__init__");
    if init {
        parts.pop();
    }
    (!parts.is_empty() && parts.iter().all(|part| writable(part))).then_some((parts, init))
}

/// A file's module name, in its parts, and whether the file is an
/// `__init__.py`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Named<'file> {
    /// The parts of the module name.
    parts: Vec<&'file str>,
    /// Whether the file is an `__init__.py`, which names its folder.
    init: bool,
}

impl<'file> Named<'file> {
    /// Returns the module name of the file at `path`, the file `file` of
    /// the codebase of `lookups`: its name under the deepest root by which
    /// the lookup, in the file's own search order, gives that file, alone
    /// or among several (1.10, 2.41, 2.49); none where no root's name gives it
    /// (1.11).
    pub(super) fn of(path: &'file str, file: usize, lookups: &mut Lookups<'_, '_>) -> Option<Self> {
        let index = lookups.index();
        let order = index.order_of(file);
        let mut paths: Vec<&str> = index
            .roots()
            .iter()
            .filter_map(|root| under(root, path))
            .collect();
        paths.sort_by_key(|from_root| from_root.len());
        paths
            .into_iter()
            .filter_map(name_at)
            .find(|(parts, _)| {
                let looked = lookups.look_up(order, &parts.join("."));
                looked.iter().any(|looked| looked.given().contains(&file))
            })
            .map(|(parts, init)| Self { parts, init })
    }

    /// Returns the module name, its parts joined by dots.
    pub(super) fn module(&self) -> String {
        self.parts.join(".")
    }

    /// Returns the parts of the file's package, which a relative name is
    /// read from (2.23): its module name where it is an `__init__.py`,
    /// and that name less its last part otherwise; none where that leaves
    /// no part.
    pub(super) fn package(&self) -> Option<&[&'file str]> {
        let kept = self.parts.len().saturating_sub(usize::from(!self.init));
        self.parts.get(..kept).filter(|parts| !parts.is_empty())
    }
}
