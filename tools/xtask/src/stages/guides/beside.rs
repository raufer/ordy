// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-009`: no `CLAUDE.md` sits in a folder that holds a hub.
//!
//! The hub is the one file of its folder that an agent reads. Where a
//! `CLAUDE.md` sits beside it, Claude Code reads that file and stops reading
//! the hub, so the folder's rules are not read there. The file is found by
//! its name, as the walk of the tree lists it.

use crate::finding::Finding;
use crate::stages::guides::Scope;
use crate::stages::guides::tree::{Tree, hub_path};

/// The lint's id.
pub const LINT: &str = "GUIDE-009";

/// The name of the file that no folder holds beside a hub.
pub const NAME: &str = "CLAUDE.md";

/// Returns `GUIDE-009`'s findings over the folders of the hubs that `scope`
/// judges.
#[must_use]
pub fn findings(tree: &Tree, scope: &Scope) -> Vec<Finding> {
    tree.hubs
        .keys()
        .filter(|folder| scope.covers(folder))
        .filter_map(|folder| {
            let beside = if folder.is_empty() {
                NAME.to_owned()
            } else {
                format!("{folder}/{NAME}")
            };
            tree.entries.contains(&beside).then(|| {
                Finding::new(
                    LINT,
                    &beside,
                    1,
                    &format!(
                        "`{beside}` sits beside the hub `{}`, and Claude Code then reads it and stops reading the hub",
                        hub_path(folder)
                    ),
                    "Move each of its lines to the hub, to the section that owns it, and remove the file",
                )
            })
        })
        .collect()
}

/// Returns whether `path`, from the top, is a file of that name.
#[must_use]
pub fn names(path: &str) -> bool {
    path.rsplit('/').next() == Some(NAME)
}

#[cfg(test)]
mod tests {
    use super::{findings, names};
    use crate::stages::guides::Scope;
    use crate::stages::guides::tree::Tree;
    use std::collections::BTreeSet;

    /// A tree whose root and `tools` hold a hub, with `entries` beside them.
    fn tree(entries: &[&str]) -> Tree {
        let mut tree = Tree::default();
        for folder in ["", "tools"] {
            tree.hubs.insert(folder.to_owned(), "A hub.\n".to_owned());
        }
        tree.entries = entries.iter().map(|path| (*path).to_owned()).collect();
        tree
    }

    /// A `CLAUDE.md` in a folder that holds a hub is a finding at that file, and one in a folder with no hub is none.
    ///
    /// Scenario: the root and `tools` each hold a hub. A `CLAUDE.md` sits at the top, in `tools`, and in `docs`, which holds no hub; a file named `CLAUDE.md.txt` and one named `claude.md` sit in `tools` too. Then the tree holds none of them.
    ///
    /// Expected behavior:
    /// - the file at the top and the file in `tools` are one finding each, at line 1 of the file, and each names the hub it sits beside and what to do;
    /// - the file in `docs`, and the two files of another name, are none;
    /// - a tree with no such file gives nothing.
    #[test]
    fn a_claude_md_in_a_folder_that_holds_a_hub_is_a_finding() {
        let held = tree(&[
            "CLAUDE.md",
            "tools/CLAUDE.md",
            "docs/CLAUDE.md",
            "tools/CLAUDE.md.txt",
            "tools/claude.md",
        ]);

        let found: Vec<String> = findings(&held, &Scope::All)
            .iter()
            .map(ToString::to_string)
            .collect();

        assert_eq!(
            found,
            [
                "[GUIDE-009] CLAUDE.md:1: `CLAUDE.md` sits beside the hub `AGENTS.md`, and Claude Code then reads it and stops reading the hub. — fix: Move each of its lines to the hub, to the section that owns it, and remove the file.",
                "[GUIDE-009] tools/CLAUDE.md:1: `tools/CLAUDE.md` sits beside the hub `tools/AGENTS.md`, and Claude Code then reads it and stops reading the hub. — fix: Move each of its lines to the hub, to the section that owns it, and remove the file.",
            ]
        );
        assert_eq!(findings(&tree(&["tools/x.md"]), &Scope::All), []);
    }

    /// A file beside a hub outside the scope is not judged.
    ///
    /// Scenario: a `CLAUDE.md` sits at the top and in `tools`, and the scope holds the root alone.
    ///
    /// Expected behavior:
    /// - the file at the top is the one finding.
    #[test]
    fn a_file_beside_a_hub_outside_the_scope_is_not_judged() {
        let held = tree(&["CLAUDE.md", "tools/CLAUDE.md"]);
        let scope = Scope::Owners(BTreeSet::from([String::new()]));

        let paths: Vec<String> = findings(&held, &scope)
            .into_iter()
            .map(|finding| finding.path)
            .collect();

        assert_eq!(paths, ["CLAUDE.md"]);
    }

    /// A path names such a file by its last part alone.
    ///
    /// Scenario: the name at the top, in a folder, as the start of a longer name, as the end of one, in small letters, and as a folder's name.
    ///
    /// Expected behavior:
    /// - the first two are such files;
    /// - the other four are not.
    #[test]
    fn a_path_names_such_a_file_by_its_last_part_alone() {
        assert!(names("CLAUDE.md") && names("crates/faces/CLAUDE.md"));
        for path in [
            "CLAUDE.md.txt",
            "docs/NOT-CLAUDE.md",
            "docs/claude.md",
            "CLAUDE.md/notes.txt",
        ] {
            assert!(!names(path), "{path}");
        }
    }
}
