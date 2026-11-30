// SPDX-License-Identifier: MIT OR Apache-2.0
//! A repository's working tree, held to the suite's check of a tree's
//! links: with its links as links, and with each link as a plain file
//! that holds the link's text.

use ordy_tree_git::Repository;
use ports_suite::tree::{Prepared, assert_reads_links_through};

use super::made::without_links;
use crate::git::checkout;
use crate::room::{room, working};

/// The working tree of a checkout lists its links so that its listing, read through them, is the reading written out for the suite's tree of links.
///
/// Scenario: the suite's tree of links, six files, a nested repository and thirty-one links, one of each kind that a reading through links meets, is recorded in a repository whose working tree is a clean checkout of it.
///
/// Expected behavior:
/// - the working tree lists nothing beneath a link, and each link with its recorded target, byte for byte: a composed letter, a `\`, a space at the end, a `./` in front, a doubled `/`, a decomposed letter, a line feed at the end, a space at the start, a tab, `%20` and a target of 36 bytes among them;
/// - its listing is a tree's, and read through its links it is the reading written out: each file with the path of the file whose bytes it holds, the nested tree, each link left out with why, and not cut at the bound;
/// - it gives the recorded bytes at the path of the file whose bytes each file holds.
#[test]
fn the_working_tree_lists_its_links_so_that_they_are_read_through_to_the_reading_written_out() {
    let prepared = Prepared::linked();
    let folder = checkout(room(), "links-through-with", &prepared);

    let tree = working(&folder).expect("the repository has a working tree");

    assert_reads_links_through(&tree, &prepared, &Prepared::linked_read_through());
}

/// The working tree of a checkout that holds each link as a plain file lists the same links, read through to the same reading.
///
/// Scenario: the suite's tree of links is recorded in a repository, which git clones into a second folder with `core.symlinks = false` stated for the clone, so that a plain file holds each link's text; the second working tree is listed.
///
/// Expected behavior:
/// - the second working tree lists nothing beneath a link, and each link with its recorded target, byte for byte;
/// - its listing is a tree's, and read through its links it is the reading written out for the tree of links;
/// - it gives the recorded bytes at the path of the file whose bytes each file holds.
#[test]
fn the_working_tree_without_links_lists_them_so_that_they_are_read_through_to_the_same_reading() {
    let prepared = Prepared::linked();
    let with_links = checkout(room(), "links-through-source", &prepared);
    let without = without_links(&with_links, "links-through-plain");

    let tree = Repository::open(without.path()).and_then(|repository| repository.working_tree());

    let tree = tree.expect("the second working tree is given");
    assert_reads_links_through(&tree, &prepared, &Prepared::linked_read_through());
}
