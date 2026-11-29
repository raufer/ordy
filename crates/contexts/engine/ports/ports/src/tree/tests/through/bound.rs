// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the bound on what links add to a tree, in paths and in
//! bytes, against 1.59 to 1.65 of `docs/spec/graph.md`, and of a reading
//! that ends however the links are laid.

use super::{file, left, link, through};
use crate::tree::{Entry, NotThrough, ReadThrough};

/// Returns the entries of `count` files in the folder `folder`.
pub(super) fn folder_of(folder: &str, count: usize) -> Vec<Entry> {
    let named = |number: usize| file(&format!("{folder}/f{number:05}.py"));
    (0..count).map(named).collect()
}

/// Returns how many files of `read` stand at a path that opens with
/// `prefix`.
pub(super) fn under(read: &ReadThrough<'_>, prefix: &[u8]) -> usize {
    let beneath = |file: &&crate::tree::Standing| file.path.as_bytes().starts_with(prefix);
    read.files.iter().filter(beneath).count()
}

/// Links add as many paths as the bound and no more, and every link to a folder after the first one past it is left out too.
///
/// Scenario: the entries are 5,008, so that the bound is 10,000: a folder `big` of 5,000 files; a folder `one` of one file; and seven links, `a` and `b` to `big`, `c` and `e` to `one`, `d.py` to `one/f00000.py`, `g` to `absent`, and `side/up` to `..`. In the order of their paths, `a` and `b` add 5,000 paths each.
///
/// Expected behavior:
/// - `a` and `b` are read through: 5,000 files stand under each;
/// - `c`, whose one path would be the 10,001st, is left out as past the bound, and so is `e`, after it;
/// - `d.py`, a link to a file, is read through all the same, `g` is left out as leading to nothing and `side/up` as a loop;
/// - the reading is cut at the bound.
#[test]
fn links_add_as_many_paths_as_the_bound_and_each_link_to_a_folder_from_the_first_past_it_is_left_out()
 {
    let mut entries = folder_of("big", 5_000);
    entries.extend(folder_of("one", 1));
    entries.extend([
        link("a", "big"),
        link("b", "big"),
        link("c", "one"),
        link("d.py", "one/f00000.py"),
        link("e", "one"),
        link("g", "absent"),
        link("side/up", ".."),
    ]);

    let read = through(&entries);

    assert_eq!((under(&read, b"a/"), under(&read, b"b/")), (5_000, 5_000));
    assert_eq!(
        read.left_out,
        left(&[
            ("c", NotThrough::Bound),
            ("e", NotThrough::Bound),
            ("g", NotThrough::Nothing),
            ("side/up", NotThrough::Loop),
        ])
    );
    assert_eq!(under(&read, b"d.py"), 1);
    assert!(read.cut);
}

/// A link to a folder that stands after one past the bound is left out as past the bound too, though what it would add fits.
///
/// Scenario: the entries are a folder `big` of 6,000 files, a folder `one` of one file, and the links `m` and `n` to `big` and `o` to `one`: the bound is 10,000. `m` adds 6,000 paths; `n` would bring them to 12,000; `o` would add one path to the 6,000.
///
/// Expected behavior:
/// - `m` is read through, and `n` is left out as past the bound;
/// - `o`, after `n` in the order of the paths, is left out as past the bound too, and no file stands under it;
/// - the reading is cut at the bound.
#[test]
fn a_link_to_a_folder_after_one_past_the_bound_is_left_out_though_it_would_fit() {
    let mut entries = folder_of("big", 6_000);
    entries.extend(folder_of("one", 1));
    entries.extend([link("m", "big"), link("n", "big"), link("o", "one")]);

    let read = through(&entries);

    assert_eq!((under(&read, b"m/"), under(&read, b"n/")), (6_000, 0));
    assert_eq!(
        read.left_out,
        left(&[("n", NotThrough::Bound), ("o", NotThrough::Bound)])
    );
    assert_eq!(under(&read, b"o/"), 0);
    assert!(read.cut);
}

/// Which link is past the bound is decided in the order of the links' paths, whatever order the entries are given in.
///
/// Scenario: the entries are a folder `big` of 5,001 files and the links `m` and `z` to it, given with `z` first and again with `m` first: the bound is 10,000, and the two links together would add 10,002 paths.
///
/// Expected behavior:
/// - in both orders `m`, the first by its path, is read through, and `z` is left out as past the bound;
/// - the two readings are the same.
#[test]
fn the_link_past_the_bound_is_the_later_by_its_path_whatever_order_the_entries_are_given_in() {
    let mut entries = vec![link("z", "big"), link("m", "big")];
    entries.extend(folder_of("big", 5_001));

    let reversed: Vec<Entry> = entries.iter().rev().cloned().collect();

    let (read, otherwise) = (through(&entries), through(&reversed));

    assert_eq!((under(&read, b"m/"), under(&read, b"z/")), (5_001, 0));
    assert_eq!(read.left_out, left(&[("z", NotThrough::Bound)]));
    assert_eq!(read, otherwise);
}

/// The bound is the number of the tree's entries where that is more than 10,000.
///
/// Scenario: the members are two lists of entries, each a folder `big` of files and the link `a` to it: one of 10,001 files, 10,002 entries in all, and one of 10,002 files beside a second link, `b`, to `big`, 10,004 entries in all.
///
/// Expected behavior:
/// - in the first, `a` adds 10,001 paths, which the bound of 10,002 holds, and the reading is not cut at the bound;
/// - in the second, `a` adds 10,002 paths, and `b`, which would bring them to 20,004, is left out as past the bound of 10,004.
#[test]
fn the_bound_is_the_number_of_the_tree_s_entries_where_that_is_more_than_10_000() {
    let mut first = folder_of("big", 10_001);
    first.push(link("a", "big"));
    let mut second = folder_of("big", 10_002);
    second.extend([link("a", "big"), link("b", "big")]);

    let (first, second) = (through(&first), through(&second));

    assert_eq!(
        (first.files.len(), first.left_out, first.cut),
        (20_002, Vec::new(), false)
    );
    assert_eq!(second.files.len(), 20_004);
    assert_eq!(second.left_out, left(&[("b", NotThrough::Bound)]));
    assert!(second.cut);
}

/// A link that is read through under another counts as one path of what that one adds, with what stands under it.
///
/// Scenario: the members are two lists of entries, each with a folder `far` of files, a folder `near` that holds the link `near/n` to `../far` and nothing else, and the links `a`, `b` and `c` to `near`: in one `far` holds 3,332 files, in the other 3,333, so that the bound is 10,000 in both. Under each of the three stand the link `n` and what it gives.
///
/// Expected behavior:
/// - with 3,332 files, each of the three adds 3,333 paths, 9,999 in all, and is read through: 3,332 files stand under `c/n`; and `near/n`, after them, is left out as past the bound;
/// - with 3,333 files, each adds 3,334, and `c`, with which they would be 10,002, is left out as past the bound, nothing standing under it, and so is `near/n`, after it.
#[test]
fn a_link_read_through_under_another_counts_as_one_path_with_what_stands_under_it() {
    let tree = |files: usize| {
        let mut entries = folder_of("far", files);
        entries.push(link("near/n", "../far"));
        entries.extend(["a", "b", "c"].map(|at| link(at, "near")));
        entries
    };
    let (fits, passes) = (tree(3_332), tree(3_333));

    let (fits, passes) = (through(&fits), through(&passes));

    assert_eq!(under(&fits, b"c/n/"), 3_332);
    assert_eq!(fits.left_out, left(&[("near/n", NotThrough::Bound)]));
    assert_eq!((under(&passes, b"b/n/"), under(&passes, b"c/")), (3_333, 0));
    assert_eq!(
        passes.left_out,
        left(&[("c", NotThrough::Bound), ("near/n", NotThrough::Bound)])
    );
}

/// Folders that each link to every other are read up to the bound and no further.
///
/// Scenario: the entries are twenty folders, `d00` to `d19`, each with one file and a link to each of the other nineteen, 400 entries in all. Read with no bound, the links would add more paths than a machine holds.
///
/// Expected behavior:
/// - each of the 380 links is left out at its own path as past the bound, and no link is left out at another path;
/// - the files are the twenty that the tree lists, and the reading is cut at the bound.
#[test]
fn folders_that_each_link_to_every_other_are_read_up_to_the_bound_and_no_further() {
    let mut entries = Vec::new();
    for from in 0..20 {
        entries.push(file(&format!("d{from:02}/f.py")));
        for to in (0..20).filter(|to| *to != from) {
            entries.push(link(
                &format!("d{from:02}/to{to:02}"),
                &format!("../d{to:02}"),
            ));
        }
    }

    let read = through(&entries);

    let bound = |left: &&crate::tree::LeftOut| left.why == NotThrough::Bound;
    assert_eq!(
        (
            read.left_out.iter().filter(bound).count(),
            read.left_out.len()
        ),
        (380, 380)
    );
    assert_eq!((read.files.len(), read.cut), (20, true));
}

/// A chain of links of any length is read, and a chain of folders that each hold a link to the next is read through to its end.
///
/// Scenario: the members are two lists of entries. In one, 8,000 links at the top each lead to the next, `l0000` to `l0001` and so on, and the last to the file `end.py`. In the other, 600 folders each hold one file and the link `n` to the next folder, the last holding its file alone.
///
/// Expected behavior:
/// - each of the 8,000 links holds the bytes of `end.py`, none is left out, and the reading is not cut at the bound;
/// - under the first folder's link stands the file of each of the 599 folders after it, the last one 599 links deep;
/// - the second tree, whose links would add far more than the bound in all, is cut at the bound.
#[test]
fn a_chain_of_links_of_any_length_is_read_to_its_end() {
    let mut chain = vec![file("end.py")];
    for number in 0..8_000 {
        let next = format!("l{:04}", number + 1);
        let target = if number == 7_999 { "end.py" } else { &next };
        chain.push(link(&format!("l{number:04}"), target));
    }
    let mut comb = Vec::new();
    for number in 0..600 {
        comb.push(file(&format!("d{number:03}/f.py")));
        if number < 599 {
            let next = format!("../d{:03}", number + 1);
            comb.push(link(&format!("d{number:03}/n"), &next));
        }
    }

    let (chain, comb) = (through(&chain), through(&comb));

    let to_the_end = |file: &crate::tree::Standing| file.bytes_of.as_bytes() == b"end.py";
    assert!(chain.files.iter().all(to_the_end));
    assert_eq!(
        (chain.files.len(), chain.left_out.len(), chain.cut),
        (8_001, 0, false)
    );
    assert_eq!(under(&comb, b"d000/n/"), 599);
    let deepest = [b"d000".as_slice(), &b"/n".repeat(599), b"/f.py"].concat();
    let is_deepest = |file: &crate::tree::Standing| file.path.as_bytes() == deepest;
    assert!(comb.files.iter().any(is_deepest));
    assert!(comb.cut);
}

/// The links to folders are taken in the order of their whole paths, byte by byte, and not folder by folder.
///
/// Scenario: the entries are a folder `big` of 6,000 files and two links to it, `m-n/all` and `m/all`: the bound is 10,000, and the two together would add 12,000 paths. Byte by byte `m-n/all` is the first, since `-` stands before `/`; folder by folder `m` would be.
///
/// Expected behavior:
/// - `m-n/all` is read through: 6,000 files stand under it;
/// - `m/all` is left out as past the bound, nothing standing under it.
#[test]
fn the_links_are_taken_in_the_order_of_their_whole_paths_byte_by_byte() {
    let mut entries = folder_of("big", 6_000);
    entries.extend([link("m/all", "../big"), link("m-n/all", "../big")]);

    let read = through(&entries);

    assert_eq!(
        (under(&read, b"m-n/all/"), under(&read, b"m/all/")),
        (6_000, 0)
    );
    assert_eq!(read.left_out, left(&[("m/all", NotThrough::Bound)]));
}

/// A link that is past the bound at its own path is read through at each path at which it stands under a link that is read through.
///
/// Scenario: the entries are a folder `big` of 4,000 files, the link `hub/in` to `../big`, and the links `a`, `b` and `c` to `hub`: the bound is 10,000. Each of the three would add 4,001 paths, the link `in` and what it gives; `hub/in` stands after them in the order of paths.
///
/// Expected behavior:
/// - `a` and `b` are read through, and `in` is read through under each: 4,000 files stand under `a/in` and under `b/in`;
/// - `c`, with which the paths would be 12,003, is left out as past the bound, and so is `hub/in` at its own path, after it: nothing stands under either;
/// - the reading is cut at the bound.
#[test]
fn a_link_past_the_bound_at_its_own_path_is_read_through_under_links_that_are_read_through() {
    let mut entries = folder_of("big", 4_000);
    entries.extend([
        link("hub/in", "../big"),
        link("a", "hub"),
        link("b", "hub"),
        link("c", "hub"),
    ]);

    let read = through(&entries);

    assert_eq!(
        (under(&read, b"a/in/"), under(&read, b"b/in/")),
        (4_000, 4_000)
    );
    assert_eq!(
        read.left_out,
        left(&[("c", NotThrough::Bound), ("hub/in", NotThrough::Bound)])
    );
    assert_eq!((under(&read, b"c/"), under(&read, b"hub/in/")), (0, 0));
    assert!(read.cut);
}
