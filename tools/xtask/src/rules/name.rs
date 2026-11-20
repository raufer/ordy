// SPDX-License-Identifier: MIT OR Apache-2.0
//! No catch-all file or folder inside a crate (`NAME-004`): a name of
//! [`REFUSED`] says a role and no concept, so that one role gathers there
//! across concepts and the path says nothing of what it holds.
//!
//! A Rust file is judged by its name less `.rs`, and a folder by its own
//! name, each as it is spelled. The crate's own folder is not judged: it is
//! the crate's word, and the folders above it are the rows, so `crates/utils`
//! is a row and no folder of a crate.

use crate::finding::Finding;
use crate::rules::listing::{self, Folder};

/// The id of a file or a folder with a catch-all name.
pub const LINT: &str = "NAME-004";

/// The names that no Rust file and no folder of a crate carries.
pub const REFUSED: [&str; 6] = ["utils", "helpers", "common", "misc", "models", "handlers"];

/// What to do with either.
const FIX: &str = "Name it for the one concept it holds, or move each part of it beside the concept that uses it.";

/// Returns a finding for each Rust file and each folder of `folders` whose
/// name is refused, the folders of the crate in `own`. A file is found at
/// its first line, and a folder at the file that names it.
#[must_use]
pub fn findings(own: &str, folders: &[Folder]) -> Vec<Finding> {
    let mut found = Vec::new();
    for folder in folders {
        if folder.path != own && REFUSED.contains(&folder.name()) {
            found.push(Finding::new(
                LINT,
                &listing::own(folder, folders),
                1,
                &format!(
                    "The folder `{}` carries a catch-all name, which says nothing of what the folder holds.",
                    folder.path
                ),
                FIX,
            ));
        }
        for name in &folder.sources {
            if name
                .strip_suffix(".rs")
                .is_some_and(|stem| REFUSED.contains(&stem))
            {
                found.push(Finding::new(
                    LINT,
                    &folder.entry(name),
                    1,
                    &format!(
                        "The file `{name}` carries a catch-all name, which says nothing of what the file holds."
                    ),
                    FIX,
                ));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::findings;
    use crate::rules::listing::Folder;

    fn folder(path: &str, sources: &[&str]) -> Folder {
        Folder {
            path: path.to_owned(),
            sources: sources.iter().map(|name| (*name).to_owned()).collect(),
            ..Folder::default()
        }
    }

    /// Each of the six names is refused, as a file and as a folder.
    ///
    /// Scenario: for each of `utils`, `helpers`, `common`, `misc`, `models`
    /// and `handlers`, a crate in `crates/faces/cli` holds `src/<name>.rs`,
    /// and a folder `src/<name>` with one file, `x.rs`.
    ///
    /// Expected behavior:
    /// - each name gives two `NAME-004` findings: the file at its first
    ///   line, and the folder at the `<name>.rs` beside it, which names it.
    #[test]
    fn each_of_the_six_names_is_refused_as_a_file_and_as_a_folder() {
        for name in ["utils", "helpers", "common", "misc", "models", "handlers"] {
            let file = format!("{name}.rs");
            let folders = [
                folder("crates/faces/cli", &[]),
                folder("crates/faces/cli/src", &[&file, "lib.rs"]),
                folder(&format!("crates/faces/cli/src/{name}"), &["x.rs"]),
            ];

            let found: Vec<String> = findings("crates/faces/cli", &folders)
                .iter()
                .map(ToString::to_string)
                .collect();

            let fix = "Name it for the one concept it holds, or move each part of it beside the concept that uses it.";
            assert_eq!(
                found,
                [
                    format!(
                        "[NAME-004] crates/faces/cli/src/{name}.rs:1: The file `{name}.rs` carries a catch-all name, which says nothing of what the file holds. — fix: {fix}"
                    ),
                    format!(
                        "[NAME-004] crates/faces/cli/src/{name}.rs:1: The folder `crates/faces/cli/src/{name}` carries a catch-all name, which says nothing of what the folder holds. — fix: {fix}"
                    ),
                ]
            );
        }
    }

    /// A folder with a refused name and no file that names it is found at
    /// the folder.
    ///
    /// Scenario: a crate holds `tests/common/fake.rs`, and no
    /// `tests/common.rs` or `tests/common/mod.rs`.
    ///
    /// Expected behavior:
    /// - the one finding is at line 1 of `crates/formats/tests/common`.
    #[test]
    fn a_refused_folder_that_no_file_names_is_found_at_the_folder() {
        let folders = [
            folder("crates/formats", &[]),
            folder("crates/formats/tests", &[]),
            folder("crates/formats/tests/common", &["fake.rs"]),
        ];

        let found = findings("crates/formats", &folders);

        let placed: Vec<(&str, u32)> = found
            .iter()
            .map(|finding| (finding.path.as_str(), finding.line))
            .collect();
        assert_eq!(placed, [("crates/formats/tests/common", 1)]);
    }

    /// A row, a crate's own folder and a name that only holds a refused word
    /// are not refused.
    ///
    /// Scenario: the crate `crates/utils/common`, in the row `utils` and
    /// itself named `common`, holds `src/lib.rs`, `src/utils_of_text.rs`,
    /// `src/text_utils.rs`, `src/Utils.rs`, and a folder `src/commons`.
    ///
    /// Expected behavior:
    /// - no finding: the row and the crate's own folder are not judged, and
    ///   a name is refused only when it is one of the six, as spelled.
    #[test]
    fn a_row_a_crate_s_own_folder_and_a_longer_name_are_not_refused() {
        let folders = [
            folder("crates/utils/common", &[]),
            folder(
                "crates/utils/common/src",
                &["Utils.rs", "lib.rs", "text_utils.rs", "utils_of_text.rs"],
            ),
            folder("crates/utils/common/src/commons", &["x.rs"]),
        ];

        assert_eq!(findings("crates/utils/common", &folders), []);
    }
}
