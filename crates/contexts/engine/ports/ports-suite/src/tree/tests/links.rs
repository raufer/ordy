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
    /// It gives every target with a plain letter and its combining accent
    /// written as the one composed letter.
    Composed,
    /// It gives of every target its first line alone.
    FirstLine,
    /// It gives of every target its first 32 bytes alone.
    Buffered,
    /// It gives every target with each name and the part `..` after it
    /// struck.
    PairsStruck,
    /// It gives every target without the white space at its start.
    StartTrimmed,
    /// It gives every target with a space for each tab.
    TabAsSpace,
    /// It gives every target with a space for each `%20`.
    PercentDecoded,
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

/// Gives each link of `entries` the target that `rule` makes of its own.
fn retarget_each(entries: &mut [Entry], rule: impl Fn(&[u8]) -> Vec<u8>) {
    for entry in entries {
        if let Stands::Link(target) = &entry.stands {
            entry.stands = Stands::Link(rule(target));
        }
    }
}

/// Returns `bytes` with `to` for each `from`.
fn replaced(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let text = String::from_utf8_lossy(bytes);
    if text.as_bytes() == bytes {
        text.replace(from, to).into_bytes()
    } else {
        bytes.to_vec()
    }
}

/// Returns `target` with each name and the part `..` after it struck, as
/// a tidying of the text of a path does.
fn pairs_struck(target: &[u8]) -> Vec<u8> {
    let mut parts: Vec<&[u8]> = Vec::new();
    for part in target.split(|byte| *byte == b'/') {
        let named = |last: &&[u8]| !last.is_empty() && *last != b"." && *last != b"..";
        if part == b".." && parts.last().is_some_and(named) {
            parts.pop();
        } else {
            parts.push(part);
        }
    }
    parts.join(&b'/')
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
            Lie::Composed => {
                retarget_each(&mut entries, |target| {
                    replaced(target, "e\u{301}", "\u{e9}")
                });
            }
            Lie::FirstLine => retarget_each(&mut entries, |target| {
                let line = target.split(|byte| *byte == b'\n').next();
                line.unwrap_or(target).to_vec()
            }),
            Lie::Buffered => retarget_each(&mut entries, |target| {
                target.get(..32).unwrap_or(target).to_vec()
            }),
            Lie::PairsStruck => retarget_each(&mut entries, pairs_struck),
            Lie::StartTrimmed => {
                retarget_each(&mut entries, |target| target.trim_ascii_start().to_vec());
            }
            Lie::TabAsSpace => retarget_each(&mut entries, |target| replaced(target, "\t", " ")),
            Lie::PercentDecoded => {
                retarget_each(&mut entries, |target| replaced(target, "%20", " "));
            }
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

/// A tree that gives each target with its letters composed fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives every target with a plain letter and its combining accent written as the one composed letter, as a system that composes names may, is held to the check. One prepared target holds such a pair: that of `links/decomposed.py`, which would then lead to `lib/café.py`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/decomposed.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/decomposed.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_each_target_with_its_letters_composed_fails_the_check_of_its_links() {
    check(Lie::Composed);
}

/// A tree that gives of each target its first line alone fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives of every target what stands before its first line feed, as a reader of a link that is written as a plain file may, is held to the check. One prepared target holds a line feed: that of `links/lined.py`, at its end, which would then lead to `lib/core.py`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/lined.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/lined.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_of_each_target_its_first_line_alone_fails_the_check_of_its_links() {
    check(Lie::FirstLine);
}

/// A tree that gives of each target its first 32 bytes alone fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that reads every target into 32 bytes, is held to the check. One prepared target holds more: that of `links/long.py`, 36 bytes, which would then name `cor` in `lib`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/long.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/long.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_of_each_target_its_first_32_bytes_alone_fails_the_check_of_its_links() {
    check(Lie::Buffered);
}

/// A tree that strikes each name and the part `..` after it from a target fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives every target tidied as text, each name struck with the part `..` after it, is held to the check. One prepared target holds such a pair: that of `links/struck.py`, `../absent/../lib/core.py`, which leads to nothing since the tree holds no `absent`, and which would then lead to `lib/core.py`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/struck.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/struck.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_strikes_a_name_and_the_part_after_it_from_a_target_fails_the_check_of_its_links() {
    check(Lie::PairsStruck);
}

/// A tree that gives each target without the white space at its start fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives every target without the white space at its start, is held to the check. One prepared target opens with a space: that of `links/led.py`, which would then lead to `lib/core.py`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/led.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/led.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_each_target_without_the_space_at_its_start_fails_the_check_of_its_links() {
    check(Lie::StartTrimmed);
}

/// A tree that gives each target with a space for each tab fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives every target with a space for each tab, is held to the check. One prepared target holds a tab: that of `links/tabbed.py`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/tabbed.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/tabbed.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_each_target_with_a_space_for_each_tab_fails_the_check_of_its_links() {
    check(Lie::TabAsSpace);
}

/// A tree that gives each target with its `%20` decoded fails the check of its links.
///
/// Scenario: the suite's tree of links, behind a tree that gives every target with a space for each `%20`, as a reader of addresses does, is held to the check. One prepared target holds `%20`: that of `links/percent.py`.
///
/// Expected behavior:
/// - the check panics, saying that the link `links/percent.py` is listed with its prepared target, byte for byte.
#[test]
#[should_panic(
    expected = "the link `links/percent.py` is listed with its prepared target, byte for byte"
)]
fn a_tree_that_gives_each_target_with_its_percent_20_decoded_fails_the_check_of_its_links() {
    check(Lie::PercentDecoded);
}
