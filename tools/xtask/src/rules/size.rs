// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sizes that Clippy cannot hold: a Rust file holds at most 500 lines
//! (`STRUCT-001`), and a folder at most 15 Rust files directly
//! (`STRUCT-006`). A function's 80 lines are Clippy's `too_many_lines`, with
//! its threshold in `clippy.toml`.
//!
//! The stage `sizes` lists what it covers from disk: every folder of each
//! crate that the change affects ([`crate::rules::listing`]). On the same
//! listing it holds the names of a crate's files and folders
//! ([`crate::rules::name`]) and the folder that holds its `mod.rs` alone
//! ([`crate::rules::lone`]). A folder's files are the Rust files that sit
//! directly in it, its own `mod.rs` among them; a folder inside it is not
//! one of them, and neither is a file of another kind, such as a recorded
//! case. Each finding states its size as the number after `holds `.
//!
//! The stage also judges the tracked files of the whole tree
//! ([`crate::rules::tracked`]), whatever the change holds. So it runs for
//! every change, as a stage does by default, and not only for one that
//! affects a crate: a change that affects none has the tracked files judged
//! alone, and the stage's note says so. Where git names no repository, the
//! note says that no tracked file was judged, and why.

use std::sync::OnceLock;

use crate::affected::{self, Scope};
use crate::context::Context;
use crate::finding::{Finding, Outcome, ToolFailure};
use crate::rules::listing::{self, Folder};
use crate::rules::{lone, name, tracked};
use crate::stage::{Kind, Stage};
use crate::stages::no_crate;
use crate::system::System;

/// The id of a file past its lines.
pub const FILE_LINT: &str = "STRUCT-001";

/// The id of a folder past its files.
pub const FOLDER_LINT: &str = "STRUCT-006";

/// The lines a file holds at most.
pub const FILE_LINES: usize = 500;

/// The Rust files a folder holds directly at most.
pub const FOLDER_FILES: usize = 15;

/// The sizes and the names of each affected crate's files and folders, and
/// the tracked files of the whole tree.
#[derive(Debug, Default)]
pub struct Sizes {
    /// Why no tracked file was judged, once a run has found that git names
    /// no repository.
    unjudged: OnceLock<String>,
}

impl Stage for Sizes {
    fn name(&self) -> &'static str {
        "sizes"
    }

    fn kind(&self) -> Kind {
        Kind::Lint
    }

    fn detail(&self, context: &Context) -> Option<String> {
        if let Some(why) = self.unjudged.get() {
            return Some(format!(
                "It did not judge the tracked files (`{}`, `{}`): {why}",
                tracked::IGNORED_LINT,
                tracked::OPTION_LINT
            ));
        }
        (affected::scope(context) == Scope::Nothing)
            .then(|| format!("It judged the tracked files alone. {}", no_crate(context)))
    }

    fn run(&self, context: &Context, system: &dyn System) -> Outcome {
        let mut outcome = tracked::judge(context, system).unwrap_or_else(|why| {
            self.unjudged.get_or_init(|| why);
            Outcome::default()
        });
        for own in listing::crates(context) {
            let folders = listing::read(system, &context.root, &own);
            for path in folders
                .iter()
                .flat_map(|folder| folder.sources.iter().map(|name| folder.entry(name)))
            {
                match system.read(&context.root.join(&path)) {
                    Ok(text) => outcome.findings.extend(file_finding(&path, &text)),
                    Err(why) => outcome.failures.push(ToolFailure::new(
                        "xtask",
                        &format!("The file `{path}` cannot be read: {why}"),
                        &format!("Make `{path}` readable, and run `cargo xtask verify` again."),
                    )),
                }
            }
            outcome.findings.extend(folder_findings(&folders));
            outcome.findings.extend(name::findings(&own, &folders));
            outcome.findings.extend(lone::findings(&folders));
        }
        outcome
    }
}

/// Returns the finding for a file past its lines, at its first line past
/// them, or `None` when it fits.
#[must_use]
pub fn file_finding(path: &str, text: &str) -> Option<Finding> {
    let lines = text.lines().count();
    (lines > FILE_LINES).then(|| {
        Finding::new(
            FILE_LINT,
            path,
            u32::try_from(FILE_LINES + 1).unwrap_or(u32::MAX),
            &format!("The file holds {lines} lines, and a file holds at most {FILE_LINES}."),
            "Split the file by concern into files of at most 500 lines each, and move each one's tests with it.",
        )
    })
}

/// Returns the findings for the folders of `folders` past their files, each
/// at the file that names the folder, or at the folder when it has none.
#[must_use]
pub fn folder_findings(folders: &[Folder]) -> Vec<Finding> {
    folders
        .iter()
        .filter(|folder| folder.sources.len() > FOLDER_FILES)
        .map(|folder| {
            Finding::new(
                FOLDER_LINT,
                &listing::own(folder, folders),
                1,
                &format!(
                    "The folder `{}` holds {} Rust files, and a folder holds at most {FOLDER_FILES}.",
                    folder.path,
                    folder.sources.len()
                ),
                "Group related files into a folder of their own, so that each folder holds at most 15.",
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{file_finding, folder_findings};
    use crate::rules::listing::Folder;

    /// A file of 500 lines fits, and one of 501 is found at line 501.
    ///
    /// Scenario: a file of 500 lines, then the same file with one line more;
    /// then a file of 500 lines whose last line has no line break.
    ///
    /// Expected behavior:
    /// - the file of 500 lines gives no finding, with or without the last
    ///   line break;
    /// - the file of 501 lines gives `STRUCT-001` at line 501, and states
    ///   its size, 501, after `holds`.
    #[test]
    fn a_file_of_500_lines_fits_and_one_of_501_is_found_at_line_501() {
        assert_eq!(file_finding("a/src/lib.rs", &"x\n".repeat(500)), None);
        assert_eq!(
            file_finding("a/src/lib.rs", &format!("{}x", "x\n".repeat(499))),
            None
        );

        let found = file_finding("a/src/lib.rs", &"x\n".repeat(501)).map(|f| f.to_string());

        assert_eq!(
            found.as_deref(),
            Some(
                "[STRUCT-001] a/src/lib.rs:501: The file holds 501 lines, and a file holds at most 500. — fix: Split the file by concern into files of at most 500 lines each, and move each one's tests with it."
            )
        );
    }

    /// A folder at `path` that holds `count` Rust files, named by number,
    /// and each file of `named` beside them.
    fn folder(path: &str, count: usize, named: &[&str]) -> Folder {
        let mut sources: Vec<String> = (1..=count).map(|index| format!("m{index:02}.rs")).collect();
        sources.extend(named.iter().map(|name| (*name).to_owned()));
        Folder {
            path: path.to_owned(),
            sources,
            ..Folder::default()
        }
    }

    /// A folder of 15 Rust files fits, and one of 16 is found at its `mod.rs`.
    ///
    /// Scenario: `a/src/stages` holds 15 Rust files, its `mod.rs` among
    /// them; then 16.
    ///
    /// Expected behavior:
    /// - 15 give no finding;
    /// - 16 give `STRUCT-006` at line 1 of the folder's `mod.rs`, and state
    ///   the size, 16, after `holds`.
    #[test]
    fn a_folder_of_15_files_fits_and_one_of_16_is_found_at_its_mod_rs() {
        assert_eq!(
            folder_findings(&[folder("a/src/stages", 14, &["mod.rs"])]),
            []
        );

        let found: Vec<String> = folder_findings(&[folder("a/src/stages", 15, &["mod.rs"])])
            .iter()
            .map(ToString::to_string)
            .collect();

        assert_eq!(
            found,
            [
                "[STRUCT-006] a/src/stages/mod.rs:1: The folder `a/src/stages` holds 16 Rust files, and a folder holds at most 15. — fix: Group related files into a folder of their own, so that each folder holds at most 15."
            ]
        );
    }

    /// A folder's size is the Rust files directly in it, and nothing else.
    ///
    /// Scenario: `a/src` holds 15 Rust files, 3 folders that each hold an
    /// entry, and 40 entries of another kind; `a/src/deep`, one of the
    /// three, holds 16 Rust files and no file that names it.
    ///
    /// Expected behavior:
    /// - `a/src` gives no finding: its folders and its other entries are not
    ///   counted;
    /// - `a/src/deep` gives the one finding, placed at the folder itself.
    #[test]
    fn a_folder_s_size_is_the_rust_files_directly_in_it() {
        let mut top = folder("a/src", 15, &[]);
        top.folders = ["deep", "one", "two"].map(str::to_owned).to_vec();
        top.others = 40;

        let found = folder_findings(&[top, folder("a/src/deep", 16, &[])]);

        let placed: Vec<(&str, u32)> = found
            .iter()
            .map(|finding| (finding.path.as_str(), finding.line))
            .collect();
        assert_eq!(placed, [("a/src/deep", 1)]);
    }
}
