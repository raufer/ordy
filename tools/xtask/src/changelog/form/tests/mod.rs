// SPDX-License-Identifier: MIT OR Apache-2.0
//! The form of a change's file: a file that has it, and each fault of the
//! form with the one finding that it gives: of the file itself, of its
//! keys, and of what each key holds.

mod file;
mod keys;
mod values;

use crate::changelog::form::{LICENCE, read};
use crate::changelog::surfaces::{self, Table};

/// A change's file, from the root.
pub(super) const PATH: &str = "changes/describe-command.toml";

/// The table of surfaces that the files are held to: two rows.
pub(super) fn table() -> Table {
    surfaces::read(
        "tools/xtask/surfaces.toml",
        "[[surface]]\nname = \"importa describe\"\ntier = \"stable\"\npins = []\n\n[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\npins = []\n",
    )
    .expect("the table reads")
}

/// The four keys of a file that has its form, one a line from line 2.
pub(super) const KEYS: &str = "kind = \"added\"\nbreaks = false\nsurfaces = [\"importa describe\"]\ntext = \"`importa describe` prints the command tree.\"\n";

/// Returns a file that has its form but for one thing: `from` in its four
/// keys is written `to`.
pub(super) fn but(from: &str, to: &str) -> String {
    assert!(KEYS.contains(from), "{from}");
    format!("{LICENCE}\n{}", KEYS.replace(from, to))
}

/// Returns each fault of the file at `path` as the line that `verify` prints.
pub(super) fn faults_at(path: &str, text: &str) -> Vec<String> {
    read(path, text, &table())
        .faults
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Returns each fault of a well-named file as the line that `verify` prints.
pub(super) fn faults(text: &str) -> Vec<String> {
    faults_at(PATH, text)
}
