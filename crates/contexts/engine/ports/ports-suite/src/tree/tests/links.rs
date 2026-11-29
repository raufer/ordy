// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies that the check of a tree's links read through must find, and
//! the tree that tells them: the in-memory form behind one lie of its
//! listing at a time.

use ports::{Entry, MemoryTree, Revision, Stands, Token, Tree, TreeError, TreePath};

use super::planted::{self, planted};
use crate::tree::{Prepared, assert_reads_links_through};

/// Names the one way in which a tree lies of its links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It lists the file that a disk gives beneath the link `links/folder`,
    /// beside the link.
    BeneathALink,
    /// It gives the target of `links/slash` tidied: without the `/` at its
    /// end.
    TidiedTarget,
    /// It gives the target of `links/folder` resolved: the folder that it
    /// leads to, from the top.
    ResolvedTarget,
    /// It names the link `links/folder` as a folder: it lists no link
    /// there, and each file of `pkg` beneath it.
    LinkAsAFolder,
}

/// A tree in memory that lies of its links in one way.
struct Liar {
    /// The honest tree.
    honest: MemoryTree,
    /// The way in which this one lies.
    lie: Lie,
}

/// Returns the suite's base as a tree that lies as `lie` says.
fn lying(lie: Lie) -> Liar {
    Liar {
        honest: Prepared::base()
            .in_memory(Revision::Fixed("r1".to_owned()))
            .expect("a prepared tree stands in memory"),
        lie,
    }
}

/// Returns the entry of a file at the path that `text` spells.
fn file(text: &str) -> Entry {
    Entry {
        path: TreePath::new(text).expect("the path is a path"),
        stands: Stands::File,
    }
}

/// Gives the link at `link` of `entries` the target `given`.
fn retarget(entries: &mut [Entry], link: &str, given: &str) {
    let at = |entry: &&mut Entry| entry.path.as_bytes() == link.as_bytes();
    for entry in entries.iter_mut().filter(at) {
        entry.stands = Stands::Link(given.as_bytes().to_vec());
    }
}

impl Tree for Liar {
    fn revision(&self) -> Revision {
        self.honest.revision()
    }

    fn entries(&self) -> Result<Vec<Entry>, TreeError> {
        let mut entries = self.honest.entries()?;
        let at = |entry: &Entry, text: &str| entry.path.as_bytes() == text.as_bytes();
        match self.lie {
            Lie::BeneathALink => entries.push(file("links/folder/kept.py")),
            Lie::TidiedTarget => retarget(&mut entries, "links/slash", "../a"),
            Lie::ResolvedTarget => retarget(&mut entries, "links/folder", "pkg"),
            Lie::LinkAsAFolder => {
                let beneath: Vec<Entry> = entries
                    .iter()
                    .filter_map(|entry| entry.path.text()?.strip_prefix("pkg/"))
                    .map(|rest| file(&format!("links/folder/{rest}")))
                    .collect();
                entries.retain(|entry| !at(entry, "links/folder"));
                entries.extend(beneath);
            }
        }
        entries.sort();
        Ok(entries)
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.honest.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        self.honest.bytes(path)
    }
}

/// Holds the tree `tree`, which lies of the suite's base, to the check of
/// its links read through.
fn check(tree: &impl Tree) {
    assert_reads_links_through(tree, &Prepared::base(), &Prepared::base_read_through());
}

/// A tree that lists a file beneath a link fails the check of its links read through.
///
/// Scenario: the suite's base, behind a tree that lists `links/folder/kept.py` as a file beside the link `links/folder`, as a disk gives it, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that nothing is listed beneath the link `links/folder`.
#[test]
#[should_panic(expected = "nothing is listed beneath the link `links/folder`")]
fn a_tree_that_lists_a_file_beneath_a_link_fails_the_check_of_its_links_read_through() {
    check(&lying(Lie::BeneathALink));
}

/// A tree that gives a link's target tidied fails the check of its links read through.
///
/// Scenario: the suite's base, behind a tree that gives the target of `links/slash`, `../a/`, without the `/` at its end, which leads to the same folder, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/slash` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/slash` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_link_s_target_tidied_fails_the_check_of_its_links_read_through() {
    check(&lying(Lie::TidiedTarget));
}

/// A tree that gives a link's target resolved fails the check of its links read through.
///
/// Scenario: the suite's base, behind a tree that gives the target of `links/folder`, `../pkg`, as `pkg`, the folder that it leads to, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/folder` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/folder` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_link_s_target_resolved_fails_the_check_of_its_links_read_through() {
    check(&lying(Lie::ResolvedTarget));
}

/// A tree that names a link to a folder as a folder fails the check of its links read through.
///
/// Scenario: the suite's base, behind a tree that lists no link at `links/folder` and each file of `pkg` beneath it as a file, as a walk that follows links does, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the listing, read through, is the answer written out.
#[test]
#[should_panic(expected = "the listing, read through, is the answer written out")]
fn a_tree_that_names_a_link_to_a_folder_as_a_folder_fails_the_check_of_its_links_read_through() {
    check(&lying(Lie::LinkAsAFolder));
}

/// A tree that gives other bytes fails the check of its links read through.
///
/// Scenario: the suite's base, behind a tree that gives each file's bytes with one byte more, is held to the check.
///
/// Expected behavior:
/// - the check panics at the bytes of the first file, `README.md`.
#[test]
#[should_panic(expected = "the bytes of the file at `README.md` are those of `README.md`")]
fn a_tree_that_gives_other_bytes_fails_the_check_of_its_links_read_through() {
    check(&planted(&Prepared::base(), "r1", planted::Lie::OtherBytes));
}
