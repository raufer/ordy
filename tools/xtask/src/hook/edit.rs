// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that judge a change, and the one decision on them: a session
//! that asks nobody does not write one ([`decide`]).
//!
//! The list is the one that `GOVERNANCE.md` gives for what its maintainer
//! approves: the workflows, this tool, and the lint, build and dependency
//! settings. The workspace's lints are a table of the root `Cargo.toml`, so
//! the whole file is held.

use crate::hook::event::Session;

/// The folders whose every file judges a change, each from the root.
pub const FOLDERS: [&str; 2] = [".github/workflows/", "tools/xtask/"];

/// The files that judge a change, each from the root.
pub const FILES: [&str; 4] = [
    "clippy.toml",
    "rust-toolchain.toml",
    ".cargo/config.toml",
    "Cargo.toml",
];

/// Returns the entry of the list that holds `path`, a path from the root,
/// or `None` when the file judges no change.
#[must_use]
pub fn judging(path: &str) -> Option<&'static str> {
    FOLDERS
        .iter()
        .find(|folder| path.starts_with(*folder))
        .or_else(|| FILES.iter().find(|file| path == **file))
        .copied()
}

/// Returns why a write to `path`, a path from the root, is refused, or
/// `None` when it goes ahead: a file that judges a change is written only
/// where a person is asked.
#[must_use]
pub fn decide(path: &str, session: Session) -> Option<String> {
    let entry = judging(path)?;
    match session {
        Session::Attended => None,
        Session::Unattended => Some(format!(
            "`{path}` is one of the files that judge a change (`{entry}`, which `GOVERNANCE.md` lists), and this session asks nobody before it writes. Make this change in a session that a person attends, and leave the file as it is here."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{FILES, FOLDERS, decide, judging};
    use crate::hook::event::Session;

    /// The list is the one that the governance page gives, whole.
    ///
    /// Scenario: the page's own text, as the repository holds it: the first
    /// sentence of its paragraph on the files that judge a change.
    ///
    /// Expected behavior:
    /// - what the sentence names in backticks is the folders of the list,
    ///   then its files, in the page's order, with the table
    ///   `[workspace.lints]` before the file that holds it;
    /// - so a file that the page gains or drops fails here.
    #[test]
    fn the_list_is_the_one_that_the_governance_page_gives() {
        let page = include_str!("../../../../GOVERNANCE.md");
        let held = page
            .lines()
            .find_map(|line| {
                line.strip_prefix("- **Every change to the files that judge a change:**")
            })
            .and_then(|rest| rest.split_once(")."))
            .map(|(sentence, _)| sentence)
            .expect("the page lists the files that judge a change");
        let named: Vec<&str> = held.split('`').skip(1).step_by(2).collect();

        let mut listed: Vec<&str> = FOLDERS.to_vec();
        listed.extend(&FILES[..3]);
        listed.push("[workspace.lints]");
        listed.extend(&FILES[3..]);
        assert_eq!(named, listed);
    }

    /// A file is held by the folder it lies in, or by its own name at the
    /// root.
    ///
    /// Scenario: a file under each folder of the list, each file of the list,
    /// a manifest that is not the root's, a file whose name only starts like
    /// a folder of the list, and a document.
    ///
    /// Expected behavior:
    /// - the first six are held, each by its entry;
    /// - `crates/formats/Cargo.toml`, `tools/xtask.md` and `README.md` are
    ///   not held.
    #[test]
    fn a_file_is_held_by_its_folder_or_by_its_name_at_the_root() {
        assert_eq!(
            judging(".github/workflows/ci.yml"),
            Some(".github/workflows/")
        );
        assert_eq!(judging("tools/xtask/src/lib.rs"), Some("tools/xtask/"));
        assert_eq!(judging("clippy.toml"), Some("clippy.toml"));
        assert_eq!(judging("rust-toolchain.toml"), Some("rust-toolchain.toml"));
        assert_eq!(judging(".cargo/config.toml"), Some(".cargo/config.toml"));
        assert_eq!(judging("Cargo.toml"), Some("Cargo.toml"));
        assert_eq!(judging("crates/formats/Cargo.toml"), None);
        assert_eq!(judging("tools/xtask.md"), None);
        assert_eq!(judging("README.md"), None);
    }

    /// A session that asks nobody is refused a file that judges a change,
    /// and nothing else.
    ///
    /// Scenario: a write to the tool's own source and a write to a document,
    /// each in a session that a person attends and in one that asks nobody.
    ///
    /// Expected behavior:
    /// - the unattended write to the tool is refused, in a sentence that
    ///   names the file, its entry and the session a person attends;
    /// - the attended write to the tool goes ahead;
    /// - the document goes ahead in both.
    #[test]
    fn a_session_that_asks_nobody_is_refused_a_file_that_judges_a_change() {
        assert_eq!(
            decide("tools/xtask/src/lib.rs", Session::Unattended),
            Some(
                "`tools/xtask/src/lib.rs` is one of the files that judge a change (`tools/xtask/`, which `GOVERNANCE.md` lists), and this session asks nobody before it writes. Make this change in a session that a person attends, and leave the file as it is here."
                    .to_owned()
            )
        );
        assert_eq!(decide("tools/xtask/src/lib.rs", Session::Attended), None);
        assert_eq!(decide("README.md", Session::Unattended), None);
        assert_eq!(decide("README.md", Session::Attended), None);
    }
}
