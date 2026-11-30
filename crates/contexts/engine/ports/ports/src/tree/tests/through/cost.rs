// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what the reading of a tree through its links costs: the
//! reading counts its own steps, the most bytes that it holds at once
//! beside the listing and the answer, and the most looks of one turn
//! over an entry (`through/cost.rs`), and each test holds them to a
//! stated multiple of the bytes of the listing and of the answer, or to
//! a stated number, on the shapes of `cost/made.rs`, each at one size
//! and at twice that size. None reads a clock. What is held is what the
//! count sees: a step for each turn of the loops that stand in the
//! reading and for each byte and each comparison of a name taken by the
//! counted roads of `through/cost.rs`, a look for each reach for a
//! folder being read or for the open folders, and the room that
//! `Walk::held` and `Reader::held` read. Not held: a loop over the
//! listing's own tables or over bytes already in hand, which takes no
//! step; a comparison on a name's `sorted()` bytes; and the library's
//! sorts. What a reading keeps on the heap in a field, or behind a row,
//! that those two do not read is held, not here, by
//! `a_reading_holds_at_most_half_its_listing_beyond_its_answer`, in a test
//! binary of its own, within the limit that the doc of `through/cost.rs`
//! names. `cost/roads.rs` holds the counted roads one by one.
//!
//! The listing's bytes are those of its paths and its targets; the
//! answer's, those of each path that it gives, a file's, a nested tree's
//! or a link's that is left out. Where a reading is cut at the bound, it
//! has read up to the bound before it gave the link up, so the bytes
//! that the bound allows are added to what its steps are held to.

use super::through;
use crate::tree::through::{Cost, spent};
use crate::tree::{Entry, Stands, read_through};

mod made;
mod roads;

use made::Fault;

/// How many steps a reading may take for each byte of its listing, of
/// its answer and, where it is cut, of what the bound allows.
const STEPS: usize = 12;

/// How many bytes a walk may hold for each byte of its listing and of
/// its answer.
const HELD: usize = 4;

/// How many looks one turn over an entry may take at the folders that a
/// walk is reading and at the open folders: at the folder being read, at
/// the open folders for a link met, and, where that link's folder is
/// read next, one to count its folder open and one to read it.
const LOOKS: usize = 4;

/// Names how the reading of a shape ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    /// Every link is read, none past the bound.
    Whole,
    /// The reading is cut at the bound.
    Cut,
    /// The entries are no tree's.
    Refused,
}

/// One shape: its name, how it is made from a size, the smaller of its
/// two sizes, and how its reading ends at both.
type Member = (&'static str, fn(usize) -> Vec<Entry>, usize, Ends);

/// What reading one tree cost, beside what the count is held to.
struct Read {
    /// How many bytes the listing's paths hold.
    paths: usize,
    /// How many bytes the listing holds: its paths and its targets.
    listing: usize,
    /// How many bytes the paths of the answer hold.
    answer: usize,
    /// How many bytes the bound allows, where the reading is cut at it.
    bound: usize,
    /// How the reading ends.
    ends: Ends,
    /// What the reading counted.
    cost: Cost,
}

/// Returns what reading `entries` cost, counted by the reading itself.
fn read(entries: &[Entry]) -> Read {
    let length = |entry: &Entry| entry.path.as_bytes().len();
    let target = |entry: &Entry| match &entry.stands {
        Stands::Link(target) => target.len(),
        Stands::File | Stands::Nested => 0,
    };
    let paths: usize = entries.iter().map(length).sum();
    spent();
    let answer = read_through(entries);
    let cost = spent();
    let (answer, ends) = match &answer {
        Err(_) => (0, Ends::Refused),
        Ok(read) => {
            let files = read.files.iter().map(|file| file.path.as_bytes().len());
            let nested = read.nested.iter().map(|path| path.as_bytes().len());
            let left = read.left_out.iter().map(|left| left.path.as_bytes().len());
            let answer = files.chain(nested).chain(left).sum();
            (answer, if read.cut { Ends::Cut } else { Ends::Whole })
        }
    };
    Read {
        paths,
        listing: paths + entries.iter().map(target).sum::<usize>(),
        answer,
        bound: if ends == Ends::Cut {
            paths.max(1_048_576)
        } else {
            0
        },
        ends,
        cost,
    }
}

/// Returns each member of `members`, at its size and at twice it, that
/// is not held: one that ends otherwise than it says; one whose steps
/// are fewer than its paths' bytes, or more than `STEPS` for each byte of
/// its listing, its answer and what the bound allows where it is cut;
/// one whose walk held more than `HELD` bytes for each byte of its
/// listing and its answer; and one of which a turn over an entry took
/// more than `LOOKS` looks. Each is named with its size and what failed.
fn unheld(members: &[Member]) -> Vec<(&'static str, usize, &'static str)> {
    let mut unheld = Vec::new();
    for (name, make, size, ends) in members {
        for size in [*size, *size * 2] {
            let read = read(&make(size));
            let whole = read.listing + read.answer;
            let faults = [
                (read.ends != *ends, "ends otherwise"),
                (read.cost.steps < read.paths, "fewer steps than bytes"),
                (read.cost.steps > STEPS * (whole + read.bound), "steps"),
                (read.cost.held > HELD * whole, "held"),
                (read.cost.looks > LOOKS, "looks"),
            ];
            let failed = faults.iter().filter(|(failed, _)| *failed);
            unheld.extend(failed.map(|(_, what)| (*name, size, *what)));
        }
    }
    unheld
}

/// Links under links are read at a cost within the multiple, in steps and in what the walk holds.
///
/// Scenario: the members are nine shapes, each read at one size and at twice it: a row of folders that each link to the next, with a file in the last alone, with a file in each, and with a file in each and links named with 255 bytes; folders that each link to every other; folders that each hold files and, first, a link to the next; a row of folders that each link to the next and back to the three before; links some forty folders deep that each lead to the next one's folder; a link listed thousands of folders deep to a folder of ten links; and a link at the top to a folder thousands deep, beside whose files a link leads back to the top. The first seven are cut at the bound, and the last two are read whole.
///
/// Expected behavior:
/// - each reading ends as its shape says, cut at the bound or whole, takes at least one step for each byte of the listing's paths, and at most 12 for each byte of the listing, of the answer and, where it is cut, of what the bound allows, its walk holds at most 4 bytes for each byte of the listing and of the answer, and no turn over an entry takes more than 4 looks.
#[test]
fn links_under_links_are_read_within_the_multiple_in_steps_and_in_what_the_walk_holds() {
    let members: [Member; 9] = [
        ("chain", |size| made::chain(size, 0, "l"), 1000, Ends::Cut),
        (
            "comb",
            |size| made::chain(size / 2, size, "l"),
            1000,
            Ends::Cut,
        ),
        (
            "comb255",
            |size| made::chain(size / 2, size, &"L".repeat(255)),
            400,
            Ends::Cut,
        ),
        ("mesh", made::mesh, 32, Ends::Cut),
        ("payload", |size| made::payload(size, size), 40, Ends::Cut),
        (
            "nestloops",
            |size| made::nest_loops(size / 4),
            2000,
            Ends::Cut,
        ),
        ("manyopen", made::many_open, 1000, Ends::Cut),
        (
            "deepopen",
            |size| made::deep_open(size, 10),
            2000,
            Ends::Whole,
        ),
        (
            "deepread",
            |size| made::deep_read(size, 20),
            1000,
            Ends::Whole,
        ),
    ];

    assert_eq!(unheld(&members), []);
}

/// Links to links and long targets are read at a cost within the multiple, in steps and in what the walk holds.
///
/// Scenario: the members are thirteen shapes, each read at one size and at twice it, and each read whole: links that each lead to the next and at last to a file, in the order of their paths and against it; links that lead nowhere; four links some thousand folders deep whose targets name a folder and the folder above it a thousand times; one link whose target is thousands of parts `.`, of empty parts, which is written from a system's root, of `../s`, of `t/..`, and of the whole way to its own folder; a name of 50,000 bytes and four targets that hold it; links whose targets each cross a hundred links to one folder; links whose targets each go through two links of a chain of links; and files whose names share 1,000 bytes, with a link to each.
///
/// Expected behavior:
/// - each reading is whole, takes at least one step for each byte of the listing's paths, and at most 12 for each byte of the listing and of the answer, its walk holds at most 4 bytes for each byte of the listing and of the answer, and no turn over an entry takes more than 4 looks.
#[test]
fn links_to_links_and_long_targets_are_read_within_the_multiple_in_steps_and_in_what_the_walk_holds()
 {
    let members: [Member; 13] = [
        ("linkchain", made::link_chain, 2000, Ends::Whole),
        ("linkchain-down", made::link_chain_down, 2000, Ends::Whole),
        ("linkloop", made::link_loop, 2000, Ends::Whole),
        (
            "longtarget",
            |size| made::long_target(size, 4, size),
            1000,
            Ends::Whole,
        ),
        ("dots-dot", |size| made::dots(size, "."), 20000, Ends::Whole),
        (
            "dots-empty",
            |size| made::dots(size, ""),
            20000,
            Ends::Whole,
        ),
        (
            "dots-updown",
            |size| made::dots(size, "../s"),
            10000,
            Ends::Whole,
        ),
        (
            "dots-inout",
            |size| made::dots(size, "t/.."),
            10000,
            Ends::Whole,
        ),
        (
            "dots-self",
            |size| made::dots(size, "../../../../p/q/r/s"),
            3000,
            Ends::Whole,
        ),
        ("bigname", made::big_name, 50000, Ends::Whole),
        (
            "crossing",
            |size| made::crossing(size, size),
            100,
            Ends::Whole,
        ),
        (
            "crossfile",
            |size| made::cross_file(size / 2, size / 2),
            2000,
            Ends::Whole,
        ),
        (
            "samenames",
            |size| made::same_names(size, 1000),
            200,
            Ends::Whole,
        ),
    ];

    assert_eq!(unheld(&members), []);
}

/// Many links and deep paths are read at a cost within the multiple, in steps and in what the walk holds.
///
/// Scenario: the members are nine shapes, each read at one size and at twice it: a folder of files and as many links to it, with names of 8 bytes and of 200, both cut at the bound; two links to a folder that holds half the entries; a folder a hundred deep with ten links to the top and ten to the folder above; links 200 folders deep to as many folders at the top; links that are left out for each reason but the bound; a folder of such links with a link to it; one file thousands of one-byte folders deep; and ten such files.
///
/// Expected behavior:
/// - each reading ends as its shape says, cut at the bound or whole, takes at least one step for each byte of the listing's paths, and at most 12 for each byte of the listing, of the answer and, where it is cut, of what the bound allows, its walk holds at most 4 bytes for each byte of the listing and of the answer, and no turn over an entry takes more than 4 looks.
#[test]
fn many_links_and_deep_paths_are_read_within_the_multiple_in_steps_and_in_what_the_walk_holds() {
    let members: [Member; 9] = [
        (
            "fan",
            |size| made::fan(size / 2, size / 2, 8),
            2000,
            Ends::Cut,
        ),
        (
            "fan-long",
            |size| made::fan(size / 2, size / 2, 200),
            400,
            Ends::Cut,
        ),
        ("intobig", made::into_big, 2000, Ends::Whole),
        ("deep", |size| made::deep(size / 20, 10), 2000, Ends::Whole),
        (
            "deepfan",
            |size| made::deep_fan(200, size / 2),
            1000,
            Ends::Whole,
        ),
        ("leftout", made::left_out, 3000, Ends::Whole),
        ("leftunder", made::left_under, 2000, Ends::Whole),
        (
            "deeppath",
            |size| made::deep_path(size, 1),
            4000,
            Ends::Whole,
        ),
        (
            "deeppath-10",
            |size| made::deep_path(size, 10),
            1000,
            Ends::Whole,
        ),
    ];

    assert_eq!(unheld(&members), []);
}

/// Entries that are no tree's are refused at a cost within the multiple.
///
/// Scenario: the members are three shapes of thousands of files in 2,000 folders, each read at one size and at twice it: one path given twice; every path given twice; and a path given beneath every other file.
///
/// Expected behavior:
/// - each is refused, at a cost of at least one step for each byte of its paths and at most 12;
/// - no walk holds a byte.
#[test]
fn entries_that_are_no_tree_s_are_refused_within_the_multiple_in_steps() {
    let members: [Member; 3] = [
        (
            "twice",
            |size| made::no_tree(size, Fault::Twice),
            4000,
            Ends::Refused,
        ),
        (
            "all-twice",
            |size| made::no_tree(size / 2, Fault::AllTwice),
            4000,
            Ends::Refused,
        ),
        (
            "all-beneath",
            |size| made::no_tree(size * 2 / 3, Fault::AllBeneath),
            4000,
            Ends::Refused,
        ),
    ];

    let held: Vec<usize> = members
        .iter()
        .flat_map(|(_, make, size, _)| [read(&make(*size)), read(&make(*size * 2))])
        .map(|read| read.cost.held)
        .collect();

    assert_eq!(unheld(&members), []);
    assert_eq!(held, [0; 6]);
}

/// A name is looked up at the cost of its own bytes, however long the path of its folder.
///
/// Scenario: a folder stands 1,000 folders deep, and then 2,000, each named by one byte: it holds the file `b/x.py` and four links, each with the target `b/..` as many times as the folder is deep and then `b/x.py`. Each of the two trees is read. A look-up by a key of the folder's whole path would take, for each of the 4,000 or 8,000 names, as many bytes as that path holds: 8 and 32 million steps.
///
/// Expected behavior:
/// - each of the four links leads to the file, so the answer holds five files;
/// - the reading takes at least one step for each byte of the listing's paths;
/// - it takes at most three steps for each byte of the listing and one for each byte of the answer: 100,240 and 200,240.
#[test]
fn a_name_is_looked_up_at_the_cost_of_its_own_bytes_however_long_the_path_of_its_folder() {
    for (depth, ceiling) in [(1000, 100_240), (2000, 200_240)] {
        let entries = made::long_target(depth, 4, depth);

        let files = through(&entries).files.len();
        let read = read(&entries);

        assert_eq!(files, 5);
        assert!(read.cost.steps >= read.paths);
        assert_eq!(3 * read.listing + read.answer, ceiling);
        assert!(
            read.cost.steps <= ceiling,
            "{} steps at a depth of {depth}",
            read.cost.steps
        );
    }
}

/// The walk under a link holds one path and a few words for each folder that it is reading, whatever is still to read under them.
///
/// Scenario: 40 folders, and then 80, each hold as many files as there are folders and, first in the order of their paths, a link `0n` to the next folder. Each of the two trees is read. Under the first link the walk reads 39 folders, or 79, one under another, before it meets a file: the longest path that it writes, `d00000/0n`, a `/0n` for each further folder and a file's name, holds 129 bytes, or 249. A walk that kept a path for each entry still to read under those folders would hold 100,000 bytes and 800,000.
///
/// Expected behavior:
/// - the reading is cut at the bound;
/// - the walk holds at least the longest path that it writes;
/// - it holds at most twice that path, and 96 bytes for each folder that it reads at once: 4,002 and 8,082.
#[test]
fn the_walk_holds_one_path_and_a_few_words_for_each_folder_that_it_reads_at_once() {
    for (folders, longest, ceiling) in [(40, 129, 4002), (80, 249, 8082)] {
        let entries = made::payload(folders, folders);

        let read = read(&entries);

        assert_eq!(read.ends, Ends::Cut);
        assert_eq!(2 * longest + 96 * (folders - 1), ceiling);
        assert!(read.cost.held >= longest);
        assert!(
            read.cost.held <= ceiling,
            "{} bytes held for {folders} folders",
            read.cost.held
        );
    }
}

/// A link met under a link is judged a loop or none in one look, however many folders stand above the folder of the link that is read through.
///
/// Scenario: a link is listed 2,000 folders deep, and then 4,000, each named by one byte, and leads to a folder `t` at the top that holds ten links, each to a folder of one file beside it. Each of the two trees is read: under the deep link each of the ten is met and read through, since none leads to a folder above the deep link's own. A walk that looked at each folder above that one, by the path of each, would take 80 and 320 million steps.
///
/// Expected behavior:
/// - nothing is left out, and the answer holds thirty files: the ten at their own paths, and each again under its link of `t` and under the deep link;
/// - the reading takes at least one step for each byte of the listing's paths;
/// - it takes at most three steps for each byte of the listing and of the answer: 151,416 and 301,416.
#[test]
fn a_link_met_under_a_link_is_judged_in_one_look_however_many_folders_stand_above() {
    for (depth, ceiling) in [(2000, 151_416), (4000, 301_416)] {
        let entries = made::deep_open(depth, 10);

        let answer = through(&entries);
        let (files, left_out) = (answer.files.len(), answer.left_out.len());
        let read = read(&entries);

        assert_eq!((files, left_out), (30, 0));
        assert!(read.cost.steps >= read.paths);
        assert_eq!(3 * (read.listing + read.answer), ceiling);
        assert!(
            read.cost.steps <= ceiling,
            "{} steps at a depth of {depth}",
            read.cost.steps
        );
    }
}
