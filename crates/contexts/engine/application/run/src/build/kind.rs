// SPDX-License-Identifier: MIT OR Apache-2.0
//! A file's kind, read from its path alone: the stand-in of the graph page's rule until the graph crate states it beside the link.

use graph::Kind;

/// Returns the kind of the file at `path`: a test file where its name is `conftest.py`, begins `test_` or ends `_test.py`, or where a folder on its path is named `tests`, each read by case; a source file otherwise.
pub(crate) fn kind(path: &str) -> Kind {
    let mut parts = path.rsplit('/');
    let name = parts.next().unwrap_or_default();
    let test = name == "conftest.py"
        || name.starts_with("test_")
        || name.ends_with("_test.py")
        || parts.any(|folder| folder == "tests");
    if test { Kind::Test } else { Kind::Source }
}
