// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the roads by which a reading could cost more than its
//! listing and its answer while each of its answers stayed the same, one
//! road to a test: a folder made by reading its whole path again, the
//! names of a folder each compared with every other, and a turn over an
//! entry that reaches every folder being read or every open folder. Each
//! is counted because the bytes, the names and the folders are taken by
//! the roads of `through/cost.rs` alone.

use super::{LOOKS, STEPS, made, read};

/// A folder is made at the cost of its own name, however deep it stands.
///
/// Scenario: one file stands 2,000 folders deep, and then 4,000, each folder named by one byte: a listing of one path of 4,006 bytes, and of 8,006. Each of the two is read. A listing that read the whole path of each folder that it makes would take 4 and 16 million steps more.
///
/// Expected behavior:
/// - the reading takes at least one step for each byte of the listing's paths;
/// - it takes at most 12 for each byte of the listing and of the answer, which is the one path again: 96,144 and 192,144.
#[test]
fn a_folder_is_made_at_the_cost_of_its_own_name_however_deep_it_stands() {
    for (depth, ceiling) in [(2000, 96_144), (4000, 192_144)] {
        let entries = made::deep_path(depth, 1);

        let read = read(&entries);

        assert!(read.cost.steps >= read.paths);
        assert_eq!(STEPS * (read.listing + read.answer), ceiling);
        assert!(
            read.cost.steps <= ceiling,
            "{} steps at a depth of {depth}",
            read.cost.steps
        );
    }
}

/// The entries are judged a tree's by comparing each name of a folder with the next alone, however many names the folder holds.
///
/// Scenario: one folder holds 3,000 files, and then 6,000, each named by seven digits: a listing of 27,000 bytes, and of 54,000. Each of the two is read. A check that compared each name with every other name of its folder would take 36 and 144 million steps more.
///
/// Expected behavior:
/// - the reading takes at least one step for each byte of the listing's paths;
/// - it takes at most 12 for each byte of the listing and of the answer, which is each path again: 648,000 and 1,296,000.
#[test]
fn the_names_of_a_folder_are_each_compared_with_the_next_alone_however_many_they_are() {
    for (files, ceiling) in [(3000, 648_000), (6000, 1_296_000)] {
        let entries = made::fan(0, files, 8);

        let read = read(&entries);

        assert!(read.cost.steps >= read.paths);
        assert_eq!(STEPS * (read.listing + read.answer), ceiling);
        assert!(
            read.cost.steps <= ceiling,
            "{} steps for {files} names",
            read.cost.steps
        );
    }
}

/// One turn of a walk reaches the folder that it is reading and asks once of the open folders, however many folders it reads at once and however many are open.
///
/// Scenario: 40 folders, and then 80, each hold as many files as there are folders and, first in the order of their paths, a link to the next folder. Each of the two trees is read: under the first link the walk reads 39 folders, or 79, one under another, each by a link that the tree lists in a folder of its own, so that as many folders are open. A turn that reached each folder being read, or each open folder, would take 39 looks or more.
///
/// Expected behavior:
/// - the most looks of one turn over an entry are 4, at both sizes: one at the folder being read, one at the open folders for the link met, one to count that link's folder open, and one to read the folder that it leads to.
#[test]
fn one_turn_of_a_walk_takes_four_looks_however_many_folders_it_reads_at_once() {
    for folders in [40, 80] {
        let entries = made::payload(folders, folders);

        let read = read(&entries);

        assert_eq!(read.cost.looks, LOOKS, "{folders} folders");
    }
}
