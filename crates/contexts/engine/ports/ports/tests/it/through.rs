// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a tree through its links, held equal to the reference model's on trees drawn from seeds (1.33 to 1.66 of `docs/spec/graph.md`). The two share no code: the model reads each target again and scans the entries, and the function reads each target once over the folders that the entries make. `through/small.rs` draws the small trees and `through/near.rs` those near the bound, which `through/bound.rs` holds the function to.

use std::collections::BTreeSet;
use std::ops::Range;

use fastrand::Rng;
use model::written as modelled;
use ordy_ports::{Entry, NotATree, NotThrough, ReadThrough, Stands, TreePath, read_through};

mod allocated;
mod bound;
mod codebase;
mod near;
mod small;

/// How many readings of the small trees are counted.
const COUNTS: usize = 14;

/// The least that 2,000 small trees drawn must hold of each count, in the
/// order of [`counted`].
const FLOORS: [usize; COUNTS] = [
    1_514, 481, 1_438, 8_731, 909, 1_353, 159, 176, 105, 21, 24, 1_084, 35, 440,
];

/// What a reading holds, in the model's own shapes: each file with the
/// path of the file whose bytes it holds, each nested tree, each link left
/// out with why, and whether the reading is cut at the bound.
type Read = (
    Vec<(Vec<u8>, Vec<u8>)>,
    Vec<Vec<u8>>,
    Vec<(Vec<u8>, modelled::NotThrough)>,
    bool,
);

/// A reading, or why the entries are no tree's, in the model's shapes.
type Held = Result<Read, modelled::NotATree>;

/// Returns `entries` as the model takes them, in another order.
fn as_modelled(entries: &[Entry], rng: &mut Rng) -> Vec<modelled::Entry> {
    let mut given: Vec<modelled::Entry> = entries
        .iter()
        .map(|entry| modelled::Entry {
            path: entry.path.as_bytes().to_vec(),
            stands: match &entry.stands {
                Stands::File => modelled::Stands::File,
                Stands::Link(target) => modelled::Stands::Link(target.clone()),
                Stands::Nested => modelled::Stands::Nested,
            },
        })
        .collect();
    rng.shuffle(&mut given);
    given
}

/// Returns what the function gives, in the model's shapes.
fn held(read: Result<ReadThrough<'_>, NotATree>) -> Held {
    let bytes = |path: &TreePath| path.as_bytes().to_vec();
    let why = |why: NotThrough| match why {
        NotThrough::Outside => modelled::NotThrough::Outside,
        NotThrough::Nothing => modelled::NotThrough::Nothing,
        NotThrough::Loop => modelled::NotThrough::Loop,
        NotThrough::Bound => modelled::NotThrough::Bound,
    };
    let read = read.map_err(|refused| match refused {
        NotATree::Twice(path) => modelled::NotATree::Twice(bytes(&path)),
        NotATree::Beneath(path) => modelled::NotATree::Beneath(bytes(&path)),
    })?;
    let files = read.files.iter();
    let left = read.left_out.iter();
    Ok((
        files
            .map(|file| (bytes(&file.path), bytes(file.bytes_of)))
            .collect(),
        read.nested.iter().map(bytes).collect(),
        left.map(|left| (bytes(&left.path), why(left.why)))
            .collect(),
        read.cut,
    ))
}

/// Returns what the model gives for `entries`, taken in another order.
fn modelled_held(entries: &[Entry], rng: &mut Rng) -> Held {
    let read = modelled::through(&as_modelled(entries, rng))?;
    Ok((read.files, read.nested, read.left_out, read.cut))
}

/// Returns the folder in which `path` stands, the top's path being empty,
/// and its own name.
fn parted(path: &[u8]) -> (&[u8], &[u8]) {
    let mut parts = path.rsplitn(2, |byte| *byte == b'/');
    let name = parts.next().unwrap_or(path);
    (parts.next().unwrap_or_default(), name)
}

/// Returns whether the folder that the link at `link` is read through
/// to, told by a file under it, stands beside a folder whose name its own
/// name opens.
fn opens_another(entries: &[Entry], files: &[(Vec<u8>, Vec<u8>)], link: &[u8]) -> bool {
    let under = files.iter().find_map(|(path, of)| {
        let rest = path.strip_prefix(link)?.strip_prefix(b"/")?;
        of.strip_suffix(rest)?.strip_suffix(b"/")
    });
    let Some(folder) = under else {
        return false;
    };
    let (above, name) = parted(folder);
    entries.iter().any(|entry| {
        let beside = entry.path.as_bytes().strip_prefix(above);
        let beside = beside.map(|rest| rest.strip_prefix(b"/").unwrap_or(rest));
        let other = beside.and_then(|rest| rest.split(|byte| *byte == b'/').next());
        other.is_some_and(|other| other != name && other.starts_with(name))
            && beside.is_some_and(|rest| rest.contains(&b'/'))
    })
}

/// Counts what the model's reading of `drawn` holds of each reading that
/// turns on a rule. At a link's own path: a link read through to a file,
/// and to a folder; one left out as leading outside, as leading to
/// nothing and as a loop. At a path through a link: a link left out, and
/// one left out as a loop; a file under another name than the file whose
/// bytes it holds; and a nested tree. Then: entries refused for a path
/// given twice, and for a path beneath an entry; a link aimed in another
/// case of a letter that leads to nothing; a link read through to a
/// folder whose name opens the name of a folder beside it; and a link
/// whose target holds a NUL byte, left out as leading to nothing.
fn counted(drawn: &small::Drawn, held: &Held) -> [usize; COUNTS] {
    let mut counts = [0; COUNTS];
    let mut count = |place: usize| {
        if let Some(at) = counts.get_mut(place) {
            *at += 1;
        }
    };
    let (files, nested, left, _) = match held {
        Ok(read) => read,
        Err(modelled::NotATree::Twice(_)) => {
            count(9);
            return counts;
        }
        Err(modelled::NotATree::Beneath(_)) => {
            count(10);
            return counts;
        }
    };
    let entries = &drawn.entries;
    let listed: BTreeSet<&[u8]> = entries.iter().map(|entry| entry.path.as_bytes()).collect();
    for entry in entries {
        let (link, Stands::Link(target)) = (entry.path.as_bytes(), &entry.stands) else {
            continue;
        };
        let as_file = files.iter().any(|(path, of)| path == link && of != path);
        let why = left
            .iter()
            .find(|(path, _)| path == link)
            .map(|(_, why)| *why);
        match (as_file, why) {
            (true, _) => count(0),
            (false, None) => {
                count(1);
                if opens_another(entries, files, link) {
                    count(12);
                }
            }
            (false, Some(modelled::NotThrough::Outside)) => count(2),
            (false, Some(modelled::NotThrough::Nothing)) => {
                count(3);
                if drawn.other_case.iter().any(|path| path == link) {
                    count(11);
                }
                if target.contains(&0) {
                    count(13);
                }
            }
            (false, Some(modelled::NotThrough::Loop)) => count(4),
            (false, Some(modelled::NotThrough::Bound)) => {}
        }
    }
    for (path, why) in left {
        if !listed.contains(path.as_slice()) {
            count(5);
            if *why == modelled::NotThrough::Loop {
                count(6);
            }
        }
    }
    for (path, of) in files {
        if !listed.contains(path.as_slice()) && parted(path).1 != parted(of).1 {
            count(7);
        }
    }
    for path in nested {
        if !listed.contains(path.as_slice()) {
            count(8);
        }
    }
    counts
}

/// Returns the first seed of `seeds` whose small tree the function reads
/// otherwise than the model, or nothing where it reads each alike, and
/// what [`counted`] counts over all of them.
fn small_trees(seeds: Range<u64>) -> (Option<u64>, [usize; COUNTS]) {
    let mut counts = [0; COUNTS];
    for seed in seeds {
        let mut rng = Rng::with_seed(seed);
        let drawn = small::tree(&mut rng);
        let expected = modelled_held(&drawn.entries, &mut rng);
        if held(read_through(&drawn.entries)) != expected {
            return (Some(seed), counts);
        }
        for (count, more) in counts.iter_mut().zip(counted(&drawn, &expected)) {
            *count += more;
        }
    }
    (None, counts)
}

/// Returns the places of `counts` that are under their `floors`.
fn under_floors<const N: usize>(counts: &[usize; N], floors: &[usize; N]) -> Vec<usize> {
    let under = |(_, (count, floor)): &(usize, (&usize, &usize))| **count < **floor;
    let places = counts.iter().zip(floors).enumerate().filter(under);
    places.map(|(place, _)| place).collect()
}

/// The function reads each small tree drawn from the seeds 0 to 1,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 0 to 1,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_0_to_1_999_as_the_model_does() {
    let (differs, counts) = small_trees(0..2_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 2,000 to 3,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 2,000 to 3,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_2_000_to_3_999_as_the_model_does() {
    let (differs, counts) = small_trees(2_000..4_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 4,000 to 5,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 4,000 to 5,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_4_000_to_5_999_as_the_model_does() {
    let (differs, counts) = small_trees(4_000..6_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 6,000 to 7,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 6,000 to 7,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_6_000_to_7_999_as_the_model_does() {
    let (differs, counts) = small_trees(6_000..8_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 8,000 to 9,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 8,000 to 9,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_8_000_to_9_999_as_the_model_does() {
    let (differs, counts) = small_trees(8_000..10_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 10,000 to 11,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 10,000 to 11,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_10_000_to_11_999_as_the_model_does() {
    let (differs, counts) = small_trees(10_000..12_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 12,000 to 13,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 12,000 to 13,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_12_000_to_13_999_as_the_model_does() {
    let (differs, counts) = small_trees(12_000..14_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 14,000 to 15,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 14,000 to 15,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_14_000_to_15_999_as_the_model_does() {
    let (differs, counts) = small_trees(14_000..16_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 16,000 to 17,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 16,000 to 17,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_16_000_to_17_999_as_the_model_does() {
    let (differs, counts) = small_trees(16_000..18_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}

/// The function reads each small tree drawn from the seeds 18,000 to 19,999 through its links as the reference model does, and refuses the same entries with the same path.
///
/// Scenario: 2,000 trees are drawn from the seeds 18,000 to 19,999 by `small::tree`: up to seven folders of six names, of which one opens another and one is another in the other case, in each some of three files and four links, at times a nested tree; three targets in five aimed at a place that the tree may hold, at times in another case of a letter, the others empty or drawn part by part; any at times written from a system's root, with a `/` at its end, or with a NUL byte in it; and one tree in twenty-five giving a path twice or beneath an entry. Each is given to the function and, in another order, to the model, and what the model reads is counted by `counted`.
///
/// Expected behavior:
/// - for no seed does the function give otherwise than the model: each file with the path of the file whose bytes it holds, each nested tree, each link left out with why, whether the reading is cut at the bound, or the refusal with its path;
/// - the trees drawn hold each of the fourteen readings counted at least as often as its floor.
#[test]
fn the_function_reads_the_small_trees_of_the_seeds_18_000_to_19_999_as_the_model_does() {
    let (differs, counts) = small_trees(18_000..20_000);

    assert_eq!(differs, None, "the first seed read otherwise");
    assert_eq!(under_floors(&counts, &FLOORS), Vec::new(), "{counts:?}");
}
