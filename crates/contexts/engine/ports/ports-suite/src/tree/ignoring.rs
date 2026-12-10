// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of which of the repository's own ignore rules a tree says
//! ignores a path, with the tree that every adapter is given for it and
//! the answers that it must give.

use std::num::NonZeroU32;

use ports::{Ignoring, Tree};

use super::asked::path;
use super::prepared::Prepared;

/// The rules at the top: a comment, `*.log` on line 2 and `/build/` on line 3.
pub const AT_THE_TOP: &str = "# written by the build\n*.log\n/build/\n";

/// The rules of `pkg`: `version.py` on line 1, and `!keep.log` on line 2,
/// which takes back what the top's `*.log` ignores there.
pub const IN_PKG: &str = "version.py\n!keep.log\n";

/// Each path asked, with the file and the line of the rule that ignores it,
/// or none where none does.
pub const IGNORED: [(&str, Option<(&str, u32)>); 9] = [
    ("pkg/version.py", Some(("pkg/.gitignore", 1))),
    ("pkg/version/__init__.py", None),
    ("app.log", Some((".gitignore", 2))),
    ("pkg/deep/x.log", Some((".gitignore", 2))),
    ("pkg/keep.log", None),
    ("build/__init__.py", Some((".gitignore", 3))),
    ("pkg/build/__init__.py", None),
    ("pkg/a.py", None),
    ("app.py", None),
];

impl Prepared {
    /// Returns the tree that every adapter is given for its ignore rules:
    /// `.gitignore` at the top, [`AT_THE_TOP`], and in `pkg`, [`IN_PKG`],
    /// with `app.py`, `pkg/__init__.py` and `pkg/a.py`; none of the paths
    /// of [`IGNORED`] that a rule ignores stands in it.
    #[must_use]
    pub fn ignoring() -> Self {
        Self::new()
            .file(".gitignore", AT_THE_TOP)
            .file("app.py", "import pkg.version\n")
            .file("pkg/.gitignore", IN_PKG)
            .file("pkg/__init__.py", "")
            .file("pkg/a.py", "a = 1\n")
    }
}

/// Returns the answers of [`IGNORED`] as a tree gives them, each line of
/// which counts from 1.
#[must_use]
pub fn ignored() -> Vec<(&'static str, Option<Ignoring>)> {
    let rule = |(file, line): (&str, u32)| {
        NonZeroU32::new(line).map(|line| Ignoring {
            file: file.to_owned(),
            line,
        })
    };
    IGNORED
        .iter()
        .map(|(asked, answer)| (*asked, answer.and_then(rule)))
        .collect()
}

/// Asserts that `tree` says which rule ignores each path of `expected`, as
/// it says. It checks that:
///
/// - each path that a rule ignores is answered with that rule's file and
///   line;
/// - each other path is answered with none, a rule that a later one takes
///   back and a rule anchored at another folder among them.
///
/// # Panics
///
/// Where the tree refuses a path or answers one otherwise.
pub fn assert_ignores<T: Tree>(tree: &T, expected: &[(&str, Option<Ignoring>)]) {
    for (asked, answer) in expected {
        let given = tree.ignored(&path(asked.as_bytes()));
        assert_eq!(
            given.as_ref(),
            Ok(answer),
            "the rule that ignores `{asked}`, as the tree says it"
        );
    }
}
