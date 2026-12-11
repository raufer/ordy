// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of the recording of a run that every cache passes: a
//! recording kept is given back to the next run of its place and of its
//! extractor alone. It panics where the cache fails it, and its doc lists
//! what it checks, which a test that calls it lists as its outcomes.

use ports::{Caches, Stored};

use super::kept::{EXTRACTOR, OTHER_EXTRACTOR, place};

/// Returns the bytes of the recording numbered `number`: a few bytes that
/// no other number gives.
fn recording(number: u8) -> Vec<u8> {
    vec![number, 9, number, 0, number, 254]
}

/// Asserts that the recording that a run keeps in `caches` is given back
/// to the next run of its place, beside the facts of its extractor alone.
/// It checks that:
///
/// - a place that no run kept a recording for gives none;
/// - a recording kept is written, and the next run is given its bytes as
///   kept;
/// - another extractor, another tree of the repository and another
///   repository are each given none;
/// - a recording kept again takes the place of the first.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_a_recording_for_the_next_run(caches: &impl Caches) {
    let here = place("/recording", "/recording");
    assert_eq!(
        caches.recording(&here, EXTRACTOR),
        None,
        "a place that no run kept a recording for gives none"
    );
    let kept = caches.keep_recording(&here, EXTRACTOR, &recording(1));
    assert_eq!(
        (kept, caches.recording(&here, EXTRACTOR)),
        (Stored::Written, Some(recording(1))),
        "a recording kept is written, and the next run is given its bytes as kept"
    );
    let others = [
        caches.recording(&here, OTHER_EXTRACTOR),
        caches.recording(&place("/recording", "/recording/worktree"), EXTRACTOR),
        caches.recording(&place("/elsewhere", "/recording"), EXTRACTOR),
    ];
    assert_eq!(
        others,
        [None, None, None],
        "another extractor, another tree and another repository are given none"
    );
    caches.keep_recording(&here, EXTRACTOR, &recording(2));
    assert_eq!(
        caches.recording(&here, EXTRACTOR),
        Some(recording(2)),
        "a recording kept again takes the place of the first"
    );
}
