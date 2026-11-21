// SPDX-License-Identifier: MIT OR Apache-2.0
//! The form of a change's file: a file that has it, and each fault of the
//! form with the one finding that it gives: of the file itself, of its
//! keys, of what each key holds, and of the surfaces that it names.

mod file;
mod keys;
mod names;
mod values;

use crate::changelog::form::read;

/// A change's file, from the root.
pub(super) const PATH: &str = "changes/describe-command.toml";

/// The licence line that a change's file opens with, written in two parts,
/// as `reuse` reads the whole tag anywhere in a file as that file's own.
pub(super) const LINE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0");

/// The four keys of a file that has its form, one a line from line 2.
pub(super) const KEYS: &str = "kind = \"added\"\nbreaks = false\nsurfaces = [\"importa describe\"]\ntext = \"`importa describe` prints the command tree.\"\n";

/// Holds that `from` stands in the four keys, and returns a file that has
/// its form but for one thing: `from` written `to`.
pub(super) fn assert_planted(from: &str, to: &str) -> String {
    assert!(KEYS.contains(from), "{from}");
    format!("{LINE}\n{}", KEYS.replace(from, to))
}

/// Returns each fault of the form of the file at `path`, as the line that
/// `verify` prints.
pub(super) fn faults_at(path: &str, text: &str) -> Vec<String> {
    read(path, text)
        .faults
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Returns each fault of the form of a well-named file, as the line that
/// `verify` prints.
pub(super) fn faults(text: &str) -> Vec<String> {
    faults_at(PATH, text)
}
