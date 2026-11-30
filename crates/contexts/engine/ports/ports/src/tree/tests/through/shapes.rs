// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the shapes whose links, read with no bound, would add
//! more than a machine holds: each counts what the answer holds at paths
//! through links against the bound, in paths and in bytes (1.60, 1.61 of
//! `docs/spec/graph.md`), and none reads a clock. Folders that each link
//! to every other are in `bound.rs`.

use super::{file, link, through};
use crate::tree::{Entry, NotThrough, ReadThrough};

/// Returns how many files of `read` stand at a path through a link, and
/// how many bytes their paths hold together.
fn through_links(read: &ReadThrough<'_>) -> (usize, usize) {
    let linked = read.files.iter().filter(|file| file.path != *file.bytes_of);
    linked.fold((0, 0), |(files, bytes), file| {
        (files + 1, bytes + file.path.as_bytes().len())
    })
}

/// Returns how many links `read` leaves out as past the bound, and how
/// many it leaves out in all.
fn past(read: &ReadThrough<'_>) -> (usize, usize) {
    let past = |left: &&crate::tree::LeftOut| left.why == NotThrough::Bound;
    (
        read.left_out.iter().filter(past).count(),
        read.left_out.len(),
    )
}

/// Returns a chain of `folders` folders, `d000` on: each but the first
/// holds the link `name` to the folder before it, and each whose number
/// `holds_a_file` takes holds the file `f`.
fn chain(folders: usize, name: &str, holds_a_file: impl Fn(usize) -> bool) -> Vec<Entry> {
    let mut entries = Vec::new();
    for number in 0..folders {
        if holds_a_file(number) {
            entries.push(file(&format!("d{number:03}/f")));
        }
        if let Some(before) = number.checked_sub(1) {
            let target = format!("../d{before:03}");
            entries.push(link(&format!("d{number:03}/{name}"), &target));
        }
    }
    entries
}

/// A chain of folders that each hold a file and a link to the one before is read up to the bound in paths: the answer holds what the links before the bound add, and nothing of the others.
///
/// Scenario: the entries are 150 folders, `d000` to `d149`, each with the file `f`, and each but the first with the link `n` to the folder before it. The link of `d001` adds one path, and the link of each folder after it two more than the one before, a file and a link at each depth: the first hundred add 10,000 paths, the bound, of 736,700 bytes.
///
/// Expected behavior:
/// - 5,050 files stand at paths through links, one at each depth under each of the hundred links, and their paths hold 373,700 bytes, under the bound's 1,048,576;
/// - the 49 links from `d101/n` on are left out as past the bound, and no other link is left out;
/// - the reading is cut at the bound.
#[test]
fn a_chain_of_folders_with_a_file_and_a_link_each_is_read_up_to_the_bound_in_paths() {
    let entries = chain(150, "n", |_| true);

    let read = through(&entries);

    assert_eq!(through_links(&read), (5_050, 373_700));
    assert_eq!(past(&read), (49, 49));
    assert!(read.cut);
}

/// A chain of folders that hold links alone is read up to the bound in paths, though the answer holds one file for each link.
///
/// Scenario: the entries are 200 folders, `d000` to `d199`: the first holds the file `f`, and each other one holds the link `n` to the folder before it and nothing else. The link of the folder `d` and a number adds as many paths as that number, the links under it and the one file at their end: the first 140 add 9,870 paths, and the next would bring them to 10,011.
///
/// Expected behavior:
/// - 140 files stand at paths through links, one under each of the 140 links, and their paths hold 20,580 bytes;
/// - the 59 links from `d141/n` on are left out as past the bound, and no other link is left out;
/// - the reading is cut at the bound.
#[test]
fn a_chain_of_folders_that_hold_links_alone_is_read_up_to_the_bound_in_paths() {
    let entries = chain(200, "n", |number| number == 0);

    let read = through(&entries);

    assert_eq!(through_links(&read), (140, 20_580));
    assert_eq!(past(&read), (59, 59));
    assert!(read.cut);
}

/// A chain of folders whose links have long names is read up to the bound in bytes, which it meets before the bound in paths.
///
/// Scenario: the entries are 40 folders, `d000` to `d039`, each with the file `f`, and each but the first with a link to the folder before it whose name is 100 bytes long. The first thirty links add 900 paths of 1,003,420 bytes, and the next would bring the bytes to 1,103,817, past 1,048,576.
///
/// Expected behavior:
/// - 465 files stand at paths through links, and their paths hold 503,750 bytes;
/// - the 9 links from that of `d031` on are left out as past the bound, and no other link is left out;
/// - the reading is cut at the bound.
#[test]
fn a_chain_of_folders_whose_links_have_long_names_is_read_up_to_the_bound_in_bytes() {
    let entries = chain(40, &"n".repeat(100), |_| true);

    let read = through(&entries);

    assert_eq!(through_links(&read), (465, 503_750));
    assert_eq!(past(&read), (9, 9));
    assert!(read.cut);
}

/// Many links in one deep folder are read up to the bound in bytes, which they meet before the bound in paths.
///
/// Scenario: the entries are the file `leaf/f` and 2,700 links, `k0000` to `k2699`, in a folder 200 folders deep, each folder named `s`, each link to `leaf` by 200 parts `..`: a link's path holds 405 bytes, and the path of the file under it 407. The tree's own paths hold 1,093,506 bytes, which is the bound in bytes, and 2,686 links add 1,093,202 of them; the bound in paths is 10,000.
///
/// Expected behavior:
/// - 2,686 files stand at paths through links, and their paths hold 1,093,202 bytes;
/// - the 14 links from `k2686` on are left out as past the bound, and no other link is left out;
/// - the reading is cut at the bound.
#[test]
fn many_links_in_one_deep_folder_are_read_up_to_the_bound_in_bytes() {
    let deep = ["s"; 200].join("/");
    let target = format!("{}leaf", "../".repeat(200));
    let mut entries = vec![file("leaf/f")];
    entries.extend((0..2_700).map(|number| link(&format!("{deep}/k{number:04}"), &target)));

    let read = through(&entries);

    assert_eq!(through_links(&read), (2_686, 1_093_202));
    assert_eq!(past(&read), (14, 14));
    assert!(read.cut);
}

/// Many links to one file give each its path that file, and the answer names the file by the entry's own path, with no copy of it for each link.
///
/// Scenario: the entries are one file whose name holds 3,000 bytes, the link `l000` to it, and 199 links, `l001` to `l199`, each to `l000`.
///
/// Expected behavior:
/// - 200 files stand at paths through links;
/// - the one file and each of the 200 are given with that file's path as the entry's own, the same place in memory: 201 in all.
#[test]
fn many_links_to_one_file_name_it_by_the_entry_s_own_path() {
    let long = "x".repeat(3_000);
    let mut entries = vec![file(&long), link("l000", &long)];
    entries.extend((1..200).map(|number| link(&format!("l{number:03}"), "l000")));
    let own = entries.first().map(|entry| &entry.path);

    let read = through(&entries);

    assert_eq!(through_links(&read).0, 200);
    let is_own =
        |file: &crate::tree::Standing<'_>| own.is_some_and(|own| std::ptr::eq(own, file.bytes_of));
    assert_eq!(read.files.iter().filter(|file| is_own(file)).count(), 201);
}
