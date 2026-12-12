// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording as a stage asks it, by path: what it holds, each path once and its places in order, and each path found.

use ordy_impact::{Actor, Ran, Recorded, Recording, Use};

/// Returns what the test records: the name `r7`, the revision `9a0b`, a whole run, and the actors a test, a folder, the run and a file.
fn recorded() -> Recorded {
    Recorded {
        name: "r7".to_owned(),
        revision: "9a0b".to_owned(),
        ran: Ran::Whole,
        actors: vec![
            Actor::Test("tests/test_prices.py".to_owned()),
            Actor::Folder("tests/api".to_owned()),
            Actor::Run,
            Actor::File("shop/files.py".to_owned()),
        ],
    }
}

/// Returns the recording of [`recorded`] whose paths are given out of their order, one of them twice, and some places out of theirs and twice.
fn recording() -> Recording {
    Recording::new(
        recorded(),
        [
            (
                "shop/prices.yaml".to_owned(),
                [vec![3, 0], vec![], vec![], vec![1]],
            ),
            ("**".to_owned(), [vec![], vec![], vec![2], vec![]]),
            ("shop/plugins".to_owned(), [vec![], vec![], vec![0], vec![]]),
            (
                "shop/prices.yaml".to_owned(),
                [vec![0], vec![], vec![], vec![]],
            ),
        ],
    )
}

/// Returns each path of `recording` with the places of each use, in the order of the paths.
fn asked(recording: &Recording) -> Vec<(String, [Vec<u32>; 4])> {
    recording
        .paths()
        .map(|used| {
            (
                used.path.to_owned(),
                Use::ALL.map(|each| used.of(each).to_vec()),
            )
        })
        .collect()
}

/// A recording is asked by path: each path once, with what each line gave it joined, each use's places in their order and once each.
///
/// Scenario: a recording is made of four lines out of their order, two of `shop/prices.yaml`, whose opened places are given `3, 0` and then `0`; it is asked for each path, for one it lacks, and for each actor.
///
/// Expected behavior:
/// - it holds three paths, in their order: `**`, listed by the run; `shop/plugins`, listed by the test; `shop/prices.yaml`, opened by the test and the file and checked by the folder;
/// - asked by path, it gives what it holds of `shop/prices.yaml`, and none of `shop/rates.yaml`;
/// - place `3` is the file `shop/files.py`, and place `4` none; what was recorded is what it was made of.
#[test]
fn a_recording_is_asked_by_path_with_each_path_once_and_its_places_in_order() {
    let recording = recording();

    let prices = recording
        .used("shop/prices.yaml")
        .map(|used| Use::ALL.map(|each| used.of(each).to_vec()));

    assert_eq!(recording.len(), 3);
    assert_eq!(
        asked(&recording),
        [
            ("**".to_owned(), [vec![], vec![], vec![2], vec![]]),
            ("shop/plugins".to_owned(), [vec![], vec![], vec![0], vec![]]),
            (
                "shop/prices.yaml".to_owned(),
                [vec![0, 3], vec![], vec![], vec![1]]
            ),
        ]
    );
    assert_eq!(prices, Some([vec![0, 3], vec![], vec![], vec![1]]));
    assert_eq!(recording.used("shop/rates.yaml"), None);
    assert_eq!(
        recording.actor(3),
        Some(&Actor::File("shop/files.py".to_owned()))
    );
    assert_eq!(recording.actor(4), None);
    assert_eq!(recording.recorded(), &recorded());
}

/// Each path of a recording is found by path, the first, the last and every one between, and a path between two is not.
///
/// Scenario: a recording of 100 paths, `p/00` to `p/99`, each opened by the test, is asked for each, and for `p/005`, `p/` and `p/990`, which fall between, before and after them.
///
/// Expected behavior:
/// - each of the 100 paths is found, holding its own path;
/// - none of the three others is.
#[test]
fn each_path_is_found_by_path_and_none_between_them() {
    let paths: Vec<String> = (0..100).map(|number| format!("p/{number:02}")).collect();
    let recording = Recording::new(
        recorded(),
        paths
            .iter()
            .map(|path| (path.clone(), [vec![0], vec![], vec![], vec![]])),
    );

    let found = paths
        .iter()
        .filter(|path| {
            recording
                .used(path)
                .is_some_and(|used| used.path == path.as_str())
        })
        .count();

    assert_eq!(found, 100);
    assert_eq!(
        ["p/005", "p/", "p/990"].map(|path| recording.used(path)),
        [None, None, None]
    );
}
