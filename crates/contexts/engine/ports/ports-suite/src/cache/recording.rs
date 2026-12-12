// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of the recording of a run that every cache passes: a
//! recording kept is given back to the next run of its place and of its
//! extractor alone, under its key alone. It panics where the cache fails
//! it, and its doc lists what it checks, which a test that calls it lists
//! as its outcomes.

use impact::{Actor, Ran, Recorded, Recording};
use ports::{Caches, Stored};

use super::kept::{EXTRACTOR, OTHER_EXTRACTOR, place};

/// The key that the check keeps its recordings under.
const KEY: &[u8] = b"run.jsonl 1";

/// A key that no recording is kept under.
const OTHER_KEY: &[u8] = b"run.jsonl 2";

/// Returns the recording numbered `number`: one whose name no other number
/// gives, in which the run as a whole opened `a.yaml`.
fn recording(number: u8) -> Recording {
    let recorded = Recorded {
        name: format!("recording {number}"),
        revision: "c1".to_owned(),
        ran: Ran::Whole,
        actors: vec![Actor::Run],
    };
    let used = [("a.yaml".to_owned(), [vec![0], vec![], vec![], vec![]])];
    Recording::new(recorded, used)
}

/// Asserts that the recording that a run keeps in `caches` is given back
/// to the next run of its place, beside the facts of its extractor alone,
/// under its key alone. It checks that:
///
/// - a place that no run kept a recording for gives none;
/// - a recording kept is written, and the next run is given it as kept;
/// - another extractor, another tree of the repository and another
///   repository are each given none;
/// - a recording asked by another key is given none;
/// - a recording kept again takes the place of the first.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_a_recording_for_the_next_run(caches: &impl Caches) {
    let here = place("/recording", "/recording");
    assert_eq!(
        caches.recording(&here, EXTRACTOR, KEY),
        None,
        "a place that no run kept a recording for gives none"
    );
    let kept = caches.keep_recording(&here, EXTRACTOR, KEY, &recording(1));
    assert_eq!(
        (kept, caches.recording(&here, EXTRACTOR, KEY)),
        (Stored::Written, Some(recording(1))),
        "a recording kept is written, and the next run is given it as kept"
    );
    let others = [
        caches.recording(&here, OTHER_EXTRACTOR, KEY),
        caches.recording(&place("/recording", "/recording/worktree"), EXTRACTOR, KEY),
        caches.recording(&place("/elsewhere", "/recording"), EXTRACTOR, KEY),
    ];
    assert_eq!(
        others,
        [None, None, None],
        "another extractor, another tree and another repository are given none"
    );
    assert_eq!(
        caches.recording(&here, EXTRACTOR, OTHER_KEY),
        None,
        "a recording asked by another key is given none"
    );
    caches.keep_recording(&here, EXTRACTOR, KEY, &recording(2));
    assert_eq!(
        caches.recording(&here, EXTRACTOR, KEY),
        Some(recording(2)),
        "a recording kept again takes the place of the first"
    );
}
