// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder exists because something lives in it (`STRUCT-009`): no folder
//! of a crate holds a `mod.rs` and nothing else.
//!
//! The lint reads names alone, and never the file's text: a `mod.rs` that
//! sits alone in its folder is a file that wants to be `<folder>.rs`,
//! whatever it holds. A folder that holds a `mod.rs` beside any other entry,
//! a file of any kind or a folder, is not found.

use crate::finding::Finding;
use crate::rules::listing::Folder;

/// The id of a folder that holds its `mod.rs` alone.
pub const LINT: &str = "STRUCT-009";

/// The file that names a folder from inside it.
const NAMES_IT: &str = "mod.rs";

/// Returns a finding for each folder of `folders` whose one entry is a
/// `mod.rs`, at that file's first line.
#[must_use]
pub fn findings(folders: &[Folder]) -> Vec<Finding> {
    folders
        .iter()
        .filter(|folder| {
            folder.sources == [NAMES_IT] && folder.folders.is_empty() && folder.others == 0
        })
        .map(|folder| {
            Finding::new(
                LINT,
                &folder.entry(NAMES_IT),
                1,
                &format!(
                    "The folder `{}` holds its `mod.rs` and nothing else, so nothing lives in it.",
                    folder.path
                ),
                &format!(
                    "Move `{}` to `{}.rs`, and remove the folder; make the folder in the change that gives it a second file.",
                    folder.entry(NAMES_IT),
                    folder.path
                ),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::findings;
    use crate::rules::listing::Folder;

    fn folder(path: &str, sources: &[&str], folders: &[&str], others: usize) -> Folder {
        let names = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
        Folder {
            path: path.to_owned(),
            sources: names(sources),
            folders: names(folders),
            others,
        }
    }

    /// A folder whose one entry is a `mod.rs` is found at that file.
    ///
    /// Scenario: `a/src/walk` holds `mod.rs` and nothing else.
    ///
    /// Expected behavior:
    /// - the one finding is `STRUCT-009` at line 1 of `a/src/walk/mod.rs`,
    ///   and its fix names `a/src/walk.rs`.
    #[test]
    fn a_folder_whose_one_entry_is_a_mod_rs_is_found_at_that_file() {
        let found: Vec<String> = findings(&[folder("a/src/walk", &["mod.rs"], &[], 0)])
            .iter()
            .map(ToString::to_string)
            .collect();

        assert_eq!(
            found,
            [
                "[STRUCT-009] a/src/walk/mod.rs:1: The folder `a/src/walk` holds its `mod.rs` and nothing else, so nothing lives in it. — fix: Move `a/src/walk/mod.rs` to `a/src/walk.rs`, and remove the folder; make the folder in the change that gives it a second file."
            ]
        );
    }

    /// A folder that holds anything beside its `mod.rs`, or one file that is
    /// no `mod.rs`, is not found.
    ///
    /// Scenario: five folders: one holds `mod.rs` and a second Rust file;
    /// one `mod.rs` and a folder; one `mod.rs` and one entry of another
    /// kind; one `main.rs` alone; one no Rust file and two other entries.
    ///
    /// Expected behavior:
    /// - none gives a finding.
    #[test]
    fn a_folder_that_holds_anything_beside_its_mod_rs_is_not_found() {
        let folders = [
            folder("a/src/two", &["mod.rs", "steps.rs"], &[], 0),
            folder("a/src/outer", &["mod.rs"], &["inner"], 0),
            folder("a/src/cases", &["mod.rs"], &[], 1),
            folder("a/tests/it", &["main.rs"], &[], 0),
            folder("a/tests/it/goldens", &[], &[], 2),
        ];

        assert_eq!(findings(&folders), []);
    }
}
