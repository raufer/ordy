// SPDX-License-Identifier: MIT OR Apache-2.0
//! The kind of a file, the byte that a snapshot keeps it in, and the kind read from a path (1.21 and 1.22 of `docs/spec/graph.md`).

/// The kind of a file: a source file, or a test file.
///
/// A builder takes the kind that it is given with the file; [`kind`]
/// reads one from a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// A source file: every file that is no test file.
    Source,
    /// A test file: one of the codebase's tests, or a file kept with them.
    Test,
}

impl Kind {
    /// Returns the byte that a snapshot keeps the kind in: 0 for a source
    /// file, 1 for a test file.
    pub(crate) const fn byte(self) -> u8 {
        match self {
            Self::Source => 0,
            Self::Test => 1,
        }
    }

    /// Returns the kind that `byte` keeps; none for any other byte.
    pub(crate) const fn of(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(Self::Source),
            1 => Some(Self::Test),
            _ => None,
        }
    }
}

/// The name of the file that pytest reads for the tests of its folder.
pub(crate) const CONFTEST_FILE: &str = "conftest.py";

/// What the name of a test file may begin with.
pub(crate) const PREFIX: &str = "test_";

/// What the name of a test file may end with.
pub(crate) const SUFFIX: &str = "_test.py";

/// The name of a folder whose files are kept with the tests.
const TESTS: &str = "tests";

/// The names that [`kind`] reads a test file by, in the order of its doc:
/// the name of a file, what a name may begin with, what it may end with,
/// and the name of a folder.
pub(crate) const TEST_NAMES: [&str; 4] = [CONFTEST_FILE, PREFIX, SUFFIX, TESTS];

/// Returns the kind of the file at `path`, a path from the codebase's
/// top: a test file where its name is `conftest.py`, where its name
/// begins with `test_` or ends with `_test.py`, or where a folder on its
/// path is named `tests`; and a source file otherwise.
///
/// The path is read as it is written, each name whole and character by
/// character, and nothing else is read: so a folder named `test`, a file
/// named `tests.py`, and a name that differs from these by its case, make
/// no file a test file.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Kind, kind};
///
/// assert_eq!(kind("billing/tests/helpers.py"), Kind::Test);
/// assert_eq!(kind("billing/test_ledger.py"), Kind::Test);
/// assert_eq!(kind("billing/ledger.py"), Kind::Source);
/// assert_eq!(kind("billing/testing/tests.py"), Kind::Source);
/// ```
#[must_use]
pub fn kind(path: &str) -> Kind {
    let (folders, name) = path.rsplit_once('/').unwrap_or(("", path));
    let named = name == CONFTEST_FILE || test_module(path);
    if named || folders.split('/').any(|folder| folder == TESTS) {
        Kind::Test
    } else {
        Kind::Source
    }
}

/// Returns whether the file at `path`, a file of a codebase, is a test
/// module, one whose tests pytest collects (2.63 of `docs/spec/graph.md`):
/// its name begins with `test_` or ends with `_test.py`. A conftest is
/// none, and nor is a helper kept beside the tests.
///
/// # Examples
///
/// ```
/// use ordy_graph::test_module;
///
/// assert!(test_module("billing/test_ledger.py"));
/// assert!(!test_module("billing/tests/helpers.py"));
/// assert!(!test_module("billing/conftest.py"));
/// ```
#[must_use]
pub fn test_module(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.starts_with(PREFIX) || name.ends_with(SUFFIX)
}

#[cfg(test)]
mod tests;
