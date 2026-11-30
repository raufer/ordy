// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lies that the check of a tree's links must find, and the tree
//! that tells them: the in-memory form behind one lie at a time, with
//! the control, which lies in nothing.

use ports::{Entry, MemoryTree, Revision, Stands, Token, Tree, TreeError, TreePath};

use crate::tree::{Prepared, assert_reads_links_through};

/// Names the one way in which a tree lies of its links.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lie {
    /// It lies in nothing.
    None,
    /// It lists the file that a disk gives beneath the link
    /// `links/folder`, beside the link.
    BeneathALink,
    /// It gives the target of `links/slash` without the `/` at its end.
    Tidied,
    /// It gives the target of `links/folder` resolved: the folder that it
    /// leads to, from the top.
    Resolved,
    /// It gives the target of `links/spaced.py` without the space at its
    /// end.
    Trimmed,
    /// It gives the target of `links/accent.py` with its letter
    /// decomposed, the other normal form of the same text.
    Decomposed,
    /// It gives the target of `links/backslash.py` with `/` for each `\`.
    Slashed,
    /// It gives the target of `links/dotted.py` without the `./` in front.
    Undotted,
    /// It gives the target of `links/doubled.py` with one `/` for two.
    Undoubled,
    /// It names the link `links/folder` as a folder: it lists no link
    /// there, and each file of `lib` beneath it.
    LinkAsAFolder,
    /// It lists `lib/core.py` twice.
    Twice,
    /// It gives the bytes of `lib/sub/deep.py` for those of `lib/core.py`.
    OtherBytes,
}

/// A tree in memory that lies of its links in one way.
struct Liar {
    /// The honest tree.
    honest: MemoryTree,
    /// The way in which this one lies.
    lie: Lie,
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
        match self.lie {
            Lie::None | Lie::OtherBytes => {}
            Lie::BeneathALink => entries.push(file("links/folder/core.py")),
            Lie::Tidied => retarget(&mut entries, "links/slash", "../lib/sub"),
            Lie::Resolved => retarget(&mut entries, "links/folder", "lib"),
            Lie::Trimmed => retarget(&mut entries, "links/spaced.py", "../lib/core.py"),
            Lie::Decomposed => retarget(&mut entries, "links/accent.py", "../lib/cafe\u{301}.py"),
            Lie::Slashed => retarget(&mut entries, "links/backslash.py", "../lib/core.py"),
            Lie::Undotted => retarget(&mut entries, "links/dotted.py", "file.py"),
            Lie::Undoubled => retarget(&mut entries, "links/doubled.py", "../lib/core.py"),
            Lie::LinkAsAFolder => {
                let beneath: Vec<Entry> = entries
                    .iter()
                    .filter_map(|entry| entry.path.text()?.strip_prefix("lib/"))
                    .map(|rest| file(&format!("links/folder/{rest}")))
                    .collect();
                entries.retain(|entry| entry.path.as_bytes() != b"links/folder");
                entries.extend(beneath);
            }
            Lie::Twice => entries.push(file("lib/core.py")),
        }
        entries.sort();
        Ok(entries)
    }

    fn tokens(&self, paths: &[TreePath]) -> Result<Vec<Token>, TreeError> {
        self.honest.tokens(paths)
    }

    fn bytes(&self, path: &TreePath) -> Result<Vec<u8>, TreeError> {
        if self.lie == Lie::OtherBytes && path.as_bytes() == b"lib/core.py" {
            return self.honest.bytes(&TreePath::new("lib/sub/deep.py")?);
        }
        self.honest.bytes(path)
    }
}

/// Holds the suite's tree of links, behind a tree that lies as `lie`
/// says, to the check of its links.
fn check(lie: Lie) {
    let honest = Prepared::linked()
        .in_memory(Revision::Fixed("r1".to_owned()))
        .expect("a prepared tree stands in memory");
    let tree = Liar { honest, lie };
    assert_reads_links_through(&tree, &Prepared::linked(), &Prepared::linked_read_through());
}

/// A tree that does not lie of its links passes the check of its links.
///
/// Scenario: the suite's tree of links, in memory behind a tree that lies in nothing, is held to the check.
///
/// Expected behavior:
/// - it lists nothing beneath a link, and each link with its prepared target, byte for byte;
/// - its listing is a tree's, and read through its links it is the reading written out: each file with the path of the file whose bytes it holds, the nested tree, each link left out with why, and not cut at the bound;
/// - it gives the prepared bytes at the path of the file whose bytes each file holds.
#[test]
fn a_tree_that_does_not_lie_of_its_links_passes_the_check_of_its_links() {
    let honest = Prepared::linked()
        .in_memory(Revision::Fixed("r1".to_owned()))
        .expect("a prepared tree stands in memory");
    let tree = Liar {
        honest,
        lie: Lie::None,
    };

    assert_reads_links_through(&tree, &Prepared::linked(), &Prepared::linked_read_through());
}

/// A tree that lists a file beneath a link fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that lists `links/folder/core.py` as a file beside the link `links/folder`, as a disk gives it, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that nothing is listed beneath the link `links/folder`.
#[test]
#[should_panic(expected = "nothing is listed beneath the link `links/folder`")]
fn a_tree_that_lists_a_file_beneath_a_link_fails_the_check_of_its_links() {
    check(Lie::BeneathALink);
}

/// A tree that gives a link's target without the `/` at its end fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/slash`, `../lib/sub/`, without the `/` at its end, which leads to the same folder, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/slash` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/slash` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_without_the_slash_at_its_end_fails_the_check_of_its_links() {
    check(Lie::Tidied);
}

/// A tree that gives a link's target resolved fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/folder` as `lib`, the folder that it leads to, from the top, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/folder` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/folder` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_resolved_fails_the_check_of_its_links() {
    check(Lie::Resolved);
}

/// A tree that gives a link's target without the white space at its end fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/spaced.py`, which ends in a space, without the space, so that it would lead to `lib/core.py`, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/spaced.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/spaced.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_without_the_space_at_its_end_fails_the_check_of_its_links() {
    check(Lie::Trimmed);
}

/// A tree that gives a link's target in another normal form of Unicode fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/accent.py` with its letter decomposed, a plain letter and a combining accent, so that it would lead to nothing, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/accent.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/accent.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_in_another_normal_form_fails_the_check_of_its_links() {
    check(Lie::Decomposed);
}

/// A tree that gives a link's target with `/` for each `\` fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/backslash.py`, which writes `\` between its parts, with `/` in their place, so that it would lead to `lib/core.py`, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/backslash.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/backslash.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_with_a_slash_for_each_backslash_fails_the_check_of_its_links() {
    check(Lie::Slashed);
}

/// A tree that gives a link's target without the `./` in front fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/dotted.py`, `./file.py`, as `file.py`, which leads to the same file, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/dotted.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/dotted.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_without_the_dot_in_front_fails_the_check_of_its_links() {
    check(Lie::Undotted);
}

/// A tree that gives a link's target with one `/` for two fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the target of `links/doubled.py`, `..//lib//core.py`, with one `/` for each two, which leads to the same file, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/doubled.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/doubled.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_a_target_with_one_slash_for_two_fails_the_check_of_its_links() {
    check(Lie::Undoubled);
}

/// A tree that names a link to a folder as a folder fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that lists no link at `links/folder` and each file of `lib` beneath it, as a tree that followed the link would, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the listing, read through its links, is the reading written out.
#[test]
#[should_panic(expected = "the listing, read through its links, is the reading written out")]
fn a_tree_that_names_a_link_to_a_folder_as_a_folder_fails_the_check_of_its_links() {
    check(Lie::LinkAsAFolder);
}

/// A tree that lists a path twice fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that lists `lib/core.py` twice, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the listing is a tree's.
#[test]
#[should_panic(expected = "the listing is a tree's")]
fn a_tree_that_lists_a_path_twice_fails_the_check_of_its_links() {
    check(Lie::Twice);
}

/// A tree that gives other bytes fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives the bytes of `lib/sub/deep.py` where `lib/core.py` is asked, is held to the check.
///
/// Expected behavior:
/// - the check panics, saying that the bytes of a file are those of `lib/core.py`.
#[test]
#[should_panic(expected = "are those of `lib/core.py`")]
fn a_tree_that_gives_other_bytes_fails_the_check_of_its_links() {
    check(Lie::OtherBytes);
}
