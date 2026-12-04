// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of the memory of a tree's folders that every cache passes:
//! a memory kept is given back to the next run of its place and of its
//! extractor alone; and, for a store that the outside can damage or close
//! to writing, what cannot be read is read as nothing kept, and a write
//! that fails refuses nothing. Each panics where the cache fails it, and
//! its doc lists what it checks, which a test that calls it lists as its
//! outcomes.

use ports::{Caches, Stored};

use super::kept::{EXTRACTOR, OTHER_EXTRACTOR, place};

/// Returns the bytes of the memory numbered `number`: a few bytes that no
/// other number gives.
fn memory(number: u8) -> Vec<u8> {
    vec![number, 7, number, 0, number, 255]
}

/// Asserts that the memory of a tree's folders that a run keeps in
/// `caches` is given back to the next run of its place, beside the facts
/// of its extractor alone. It checks that:
///
/// - a place that no run kept a memory for gives none;
/// - a memory kept is written, and the next run is given its bytes as kept;
/// - another extractor, another tree of the repository and another
///   repository are each given none;
/// - a memory kept again takes the place of the first.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_keeps_folders_for_the_next_run(caches: &impl Caches) {
    let here = place("/folders", "/folders");
    assert_eq!(
        caches.folders(&here, EXTRACTOR),
        None,
        "a place that no run kept a memory for gives none"
    );
    let kept = caches.keep_folders(&here, EXTRACTOR, &memory(1));
    assert_eq!(
        (kept, caches.folders(&here, EXTRACTOR)),
        (Stored::Written, Some(memory(1))),
        "a memory kept is written, and the next run is given its bytes as kept"
    );
    let others = [
        caches.folders(&here, OTHER_EXTRACTOR),
        caches.folders(&place("/folders", "/folders/worktree"), EXTRACTOR),
        caches.folders(&place("/elsewhere", "/folders"), EXTRACTOR),
    ];
    assert_eq!(
        others,
        [None, None, None],
        "another extractor, another tree and another repository are given none"
    );
    caches.keep_folders(&here, EXTRACTOR, &memory(2));
    assert_eq!(
        caches.folders(&here, EXTRACTOR),
        Some(memory(2)),
        "a memory kept again takes the place of the first"
    );
}

/// Asserts that the memory of a tree's folders that `caches` kept, once
/// `damage` has damaged it, is read as nothing kept, and that a run writes
/// over it. It checks that:
///
/// - a run keeps a memory and writes it;
/// - once damaged, the next run is given none;
/// - a memory kept again is given to the run after it.
///
/// `damage` is the adapter's own: a byte changed, the file cut short, or a
/// file of another kind in its place.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_reads_damaged_folders_as_nothing(caches: &impl Caches, damage: impl FnOnce()) {
    let here = place("/damaged-folders", "/damaged-folders");
    assert_eq!(
        caches.keep_folders(&here, EXTRACTOR, &memory(1)),
        Stored::Written,
        "a run keeps a memory and writes it"
    );
    damage();
    assert_eq!(
        caches.folders(&here, EXTRACTOR),
        None,
        "once damaged, the next run is given none"
    );
    caches.keep_folders(&here, EXTRACTOR, &memory(2));
    assert_eq!(
        caches.folders(&here, EXTRACTOR),
        Some(memory(2)),
        "a memory kept again is given to the run after it"
    );
}

/// Asserts that a run whose cache `close` has closed to writing refuses
/// nothing when it keeps the memory of a tree's folders, and that the next
/// run is given the memory that an earlier run kept. It checks that:
///
/// - a run keeps a memory and writes it;
/// - once closed, a run that keeps another is told that it was not
///   written, and why;
/// - the next run is given the memory that the earlier run kept.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_refuses_nothing_when_folders_are_not_written(
    caches: &impl Caches,
    close: impl FnOnce(),
) {
    let here = place("/closed-folders", "/closed-folders");
    assert_eq!(
        caches.keep_folders(&here, EXTRACTOR, &memory(1)),
        Stored::Written,
        "a run keeps a memory and writes it"
    );
    close();
    assert!(
        matches!(caches.keep_folders(&here, EXTRACTOR, &memory(2)), Stored::NotWritten(why) if !why.is_empty()),
        "once closed, a run that keeps another is told that it was not written, and why"
    );
    assert_eq!(
        caches.folders(&here, EXTRACTOR),
        Some(memory(1)),
        "the next run is given the memory that the earlier run kept"
    );
}
