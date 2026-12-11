// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording as a stage asks it, by path, and laid out as bytes for a run to keep: what it holds, and the bytes that it reads as none.

use facts::seal;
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

/// A recording laid out under a key is read back the same under that key alone, and an empty one too.
///
/// Scenario: the recording is laid out under the key `k1` and read back under `k1` and under `k2`; a recording of part of a suite with no actor and no path is laid out under the empty key and read back.
///
/// Expected behavior:
/// - under `k1` it is the same recording, and under `k2` none;
/// - the empty recording is the same too.
#[test]
fn a_recording_laid_out_under_a_key_is_read_back_the_same_under_it_alone() {
    let recording = recording();
    let empty = Recording::new(
        Recorded {
            ran: Ran::Part,
            actors: Vec::new(),
            ..recorded()
        },
        [],
    );

    let bytes = recording.laid(b"k1");

    assert_eq!(Recording::from_laid(&bytes, b"k1"), Some(recording));
    assert_eq!(Recording::from_laid(&bytes, b"k2"), None);
    assert_eq!(Recording::from_laid(&empty.laid(b""), b""), Some(empty));
}

/// Laid-out bytes with any byte changed, cut short or followed by more are no recording.
///
/// Scenario: the recording is laid out under `k1`, and each of its bytes in turn is changed by one bit; then the bytes are cut by one, and followed by a byte `0`.
///
/// Expected behavior:
/// - no byte changed reads as a recording;
/// - neither the bytes cut short nor those followed by more do.
#[test]
fn laid_out_bytes_with_any_byte_changed_cut_or_followed_are_no_recording() {
    let bytes = recording().laid(b"k1");

    let read = (0..bytes.len())
        .filter(|at| {
            let mut changed = bytes.clone();
            changed.get_mut(*at).into_iter().for_each(|byte| *byte ^= 1);
            Recording::from_laid(&changed, b"k1").is_some()
        })
        .count();
    let cut = bytes.get(..bytes.len() - 1).unwrap_or_default();
    let followed = [bytes.as_slice(), &[0]].concat();

    assert_eq!(read, 0);
    assert_eq!(Recording::from_laid(cut, b"k1"), None);
    assert_eq!(Recording::from_laid(&followed, b"k1"), None);
}

/// What a test lays out by hand, as the module's doc states the bytes: its kind byte and path for each actor, then the text of the paths, the ends, the marks and the places.
struct Laid<'a> {
    /// The byte of whether the whole suite ran.
    ran: u8,
    /// Each actor, its kind's byte and its path.
    actors: &'a [(u8, &'a str)],
    /// The text of the paths.
    paths: &'a str,
    /// The ends, the marks and the places.
    numbers: [&'a [u32]; 3],
    /// What follows the places.
    after: &'a [u8],
}

impl Laid<'_> {
    /// Returns the bytes laid out by hand under the key `k`, major 1, sealed: each count eight bytes, and each run of bytes after its count.
    fn bytes(&self) -> Vec<u8> {
        let count = |rest: &mut Vec<u8>, count: usize| {
            rest.extend(u64::try_from(count).unwrap_or(u64::MAX).to_le_bytes());
        };
        let run = |rest: &mut Vec<u8>, run: &[u8]| {
            count(rest, run.len());
            rest.extend(run);
        };
        let mut rest = Vec::new();
        for text in ["k", "r7", "9a0b"] {
            run(&mut rest, text.as_bytes());
        }
        rest.push(self.ran);
        count(&mut rest, self.actors.len());
        for (kind, path) in self.actors {
            rest.push(*kind);
            run(&mut rest, path.as_bytes());
        }
        run(&mut rest, self.paths.as_bytes());
        for numbers in self.numbers {
            count(&mut rest, numbers.len());
            for number in numbers {
                rest.extend(number.to_le_bytes());
            }
        }
        rest.extend(self.after);
        [&1_u32.to_le_bytes()[..], &seal(&[&rest]), &rest].concat()
    }
}

/// The paths `a` and `bé`, opened by the test and checked by the run, laid out by hand.
const HELD: Laid<'static> = Laid {
    ran: 1,
    actors: &[(0, "t/test_a.py"), (2, "")],
    paths: "abé",
    numbers: [&[1, 4], &[1, 1, 1, 1, 2, 2, 2, 3], &[0, 0, 1]],
    after: &[],
};

/// Sealed bytes laid out as the module's doc says are read, and those whose actors, ends, marks or paths do not hold together are none.
///
/// Scenario: the paths `a` and `bé` are laid out by hand, with ends `1, 4`, marks `1, 1, 1, 1` and `2, 2, 2, 3`, and places `0, 0, 1`, each sealed; then, each sealed again, with one thing changed: the byte of `ran` as `2`; an actor of kind `4`; the run with a path; the text `abc` with ends `1, 2`, which leave `c` over; nine marks, the last `3`; marks closing on two places of three; ends `3, 4`, the first inside `é`; marks `1, 1, 2, 1`, going back; the paths `b` and `a`, out of their order; the paths `a` and `a`, one path twice; and a byte `0` after the places.
///
/// Expected behavior:
/// - the bytes laid out by hand are the recording made of the same paths;
/// - each of the eleven changed is none.
#[test]
fn sealed_bytes_are_read_where_they_hold_together_and_none_where_they_do_not() {
    let made = Recording::new(
        Recorded {
            actors: vec![Actor::Test("t/test_a.py".to_owned()), Actor::Run],
            ..recorded()
        },
        [
            ("a".to_owned(), [vec![0], vec![], vec![], vec![]]),
            ("bé".to_owned(), [vec![0], vec![], vec![], vec![1]]),
        ],
    );
    let [ends, marks, places] = HELD.numbers;
    let changed = [
        Laid { ran: 2, ..HELD },
        Laid {
            actors: &[(4, "t/test_a.py"), (2, "")],
            ..HELD
        },
        Laid {
            actors: &[(0, "t/test_a.py"), (2, "x")],
            ..HELD
        },
        Laid {
            paths: "abc",
            numbers: [&[1, 2], marks, places],
            ..HELD
        },
        Laid {
            numbers: [ends, &[1, 1, 1, 1, 2, 2, 2, 3, 3], places],
            ..HELD
        },
        Laid {
            numbers: [ends, &[1, 1, 1, 1, 2, 2, 2, 2], places],
            ..HELD
        },
        Laid {
            numbers: [&[3, 4], marks, places],
            ..HELD
        },
        Laid {
            numbers: [ends, &[1, 1, 2, 1, 2, 2, 2, 3], places],
            ..HELD
        },
        Laid {
            paths: "ba",
            numbers: [&[1, 2], marks, places],
            ..HELD
        },
        Laid {
            paths: "aa",
            numbers: [&[1, 2], marks, places],
            ..HELD
        },
        Laid {
            after: &[0],
            ..HELD
        },
    ];

    let read: Vec<usize> = (0..changed.len())
        .filter(|at| {
            changed
                .get(*at)
                .is_some_and(|laid| Recording::from_laid(&laid.bytes(), b"k").is_some())
        })
        .collect();

    assert_eq!(Recording::from_laid(&HELD.bytes(), b"k"), Some(made));
    assert_eq!(read, Vec::<usize>::new());
}
