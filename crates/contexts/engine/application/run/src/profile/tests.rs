// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile in the engine's own words: the order that a cycle, the cycles of a profile and each list of what was not read hold.

use super::{Cycle, Files, Profile, Revision, Unread};

/// Returns the paths of `names` as owned texts, in the order given.
fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the cycle of the files at `names`, which a test gives two or more of.
fn cycle(names: &[&str]) -> Cycle {
    Cycle::of(paths(names)).unwrap()
}

/// A cycle holds its files each once, in the order of their paths, whatever order they are given in.
///
/// Scenario: a cycle is made of three paths given out of order, one of them twice, among them one that opens with a capital and one with a letter past ASCII.
///
/// Expected behavior:
/// - its files are `Z.py`, `a/b.py` and `é.py`, in that order, which is the order of the paths by code point;
/// - its size is 3, the path given twice counted once.
#[test]
fn a_cycle_holds_its_files_each_once_in_the_order_of_their_paths() {
    let cycle = cycle(&["é.py", "a/b.py", "Z.py", "a/b.py"]);

    assert_eq!(cycle.files(), ["Z.py", "a/b.py", "é.py"]);
    assert_eq!(cycle.size(), 3);
}

/// Fewer than two files make no cycle.
///
/// Scenario: a cycle is asked of no path, of one path, and of one path given twice.
///
/// Expected behavior:
/// - none of the three is a cycle;
/// - two different paths are one, of size 2.
#[test]
fn fewer_than_two_files_make_no_cycle() {
    assert_eq!(Cycle::of(paths(&[])), None);
    assert_eq!(Cycle::of(paths(&["a.py"])), None);
    assert_eq!(Cycle::of(paths(&["a.py", "a.py"])), None);
    assert_eq!(
        Cycle::of(paths(&["a.py", "b.py"])).map(|two| two.size()),
        Some(2)
    );
}

/// A profile holds its cycles the largest first, and cycles of one size in the order of their files' paths.
///
/// Scenario: a profile is made of four cycles given out of order: one of two files that opens `m.py`, one of three, one of two that opens `b.py`, and the one of three again.
///
/// Expected behavior:
/// - its cycles are the one of three files, then the one that opens `b.py`, then the one that opens `m.py`;
/// - the cycle given twice is held once.
#[test]
fn a_profile_holds_its_cycles_the_largest_first_and_then_by_their_files_paths() {
    let cycles = vec![
        cycle(&["m.py", "n.py"]),
        cycle(&["x.py", "y.py", "z.py"]),
        cycle(&["b.py", "q.py"]),
        cycle(&["z.py", "y.py", "x.py"]),
    ];

    let profile = Profile::new(
        Revision::Working,
        Files::default(),
        cycles,
        Unread::default(),
    );

    assert_eq!(
        profile.cycles(),
        [
            cycle(&["x.py", "y.py", "z.py"]),
            cycle(&["b.py", "q.py"]),
            cycle(&["m.py", "n.py"]),
        ]
    );
    assert_eq!(profile.cycles().len(), 3);
}

/// What was not read holds each list by path, each path once, and the profile holds its counts and its revision as given.
///
/// Scenario: a profile of the revision `r1`, of 5 source files and 2 test files, is made with two files that the grammar does not admit, given out of order and one twice, two files past a cap, given out of order and one twice, as a file that stopped at two caps is given, and 7 missing imports.
///
/// Expected behavior:
/// - the files not admitted are `a.py` and `b.py`, in that order, and the files past a cap `deep.py` and `nest.py`, in that order, each once;
/// - the missing imports are 7;
/// - the files are 5 source and 2 test;
/// - the revision is the fixed one, `r1`.
#[test]
fn what_was_not_read_holds_each_list_by_path_and_each_path_once() {
    let unread = Unread::new(
        paths(&["b.py", "a.py", "b.py"]),
        paths(&["nest.py", "deep.py", "nest.py"]),
        7,
    );

    let profile = Profile::new(
        Revision::Fixed("r1".to_owned()),
        Files { source: 5, test: 2 },
        Vec::new(),
        unread,
    );

    assert_eq!(profile.unread().not_admitted(), ["a.py", "b.py"]);
    assert_eq!(profile.unread().capped(), ["deep.py", "nest.py"]);
    assert_eq!(profile.unread().missing_imports(), 7);
    assert_eq!(profile.files(), Files { source: 5, test: 2 });
    assert_eq!(profile.revision(), &Revision::Fixed("r1".to_owned()));
}
