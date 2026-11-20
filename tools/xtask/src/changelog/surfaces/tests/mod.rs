// SPDX-License-Identifier: MIT OR Apache-2.0
//! The table of surfaces: in `rows.rs`, what a row holds and each fault of
//! the table with its finding; in `paths.rs`, which files a path of a row
//! names.

mod paths;
mod rows;

use crate::changelog::surfaces::{Pattern, read};

/// Where the table lies, from the root.
pub(super) const PATH: &str = "tools/xtask/surfaces.toml";

/// A table of two rows: a stable surface with two files, and one in preview
/// with one.
pub(super) const WHOLE: &str = "# The surfaces.\n[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\n  \"crates/formats/schemas/output.v1.json\",\n  \"crates/faces/cli/tests/it/goldens/json/*.json\",\n]\n\n[[surface]]\nname = \"registry.v2\"\ntier = \"preview\"\nfiles = [\"crates/formats/registry.v2.json\"]\n";

/// What the fix of a fault of `files` says.
pub(super) const FILES: &str = "Give `files` a list of paths from the repository's root, one at least, with `/` between their names; `*` stands for any characters in a path's last name alone, and `?` and `[` are not read.";

/// Returns each fault of `text` as the line that `verify` prints.
pub(super) fn faults(text: &str) -> Vec<String> {
    read(PATH, text)
        .expect_err("the table has a fault")
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// Returns a path of a row's `files`, at line 1.
pub(super) fn pattern(path: &str) -> Pattern {
    Pattern {
        path: path.to_owned(),
        line: 1,
    }
}
