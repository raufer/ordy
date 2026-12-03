// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check that a cache trusts a stamp only once it is settled: a file
//! written again within one tick of the clock of the run that kept its
//! stamp may keep that stamp, so a stamp is trusted only where its file
//! was changed `SETTLED` or more before that run began, and never where it
//! was changed after the run that asks began. It panics where the cache
//! fails it, and its doc lists what it checks, which a test that calls it
//! lists as its outcomes.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ports::{Cache, Caches, SETTLED, Stored};

use super::kept::{EXTRACTOR, File, file, gives, keep_as_read, keep_made, opened, place};

/// The start of the run that keeps the stamps, in nanoseconds since the
/// Unix epoch: a second of the year 2008.
const KEPT: i128 = 1_200_000_000_000_000_000;

/// Returns `file` with its bytes changed at `modified` and its record at
/// `changed`, each in nanoseconds since the Unix epoch.
fn changed_at(mut file: File, modified: i128, changed: i128) -> File {
    file.stamp.modified = modified;
    file.stamp.changed = changed;
    file
}

/// Returns the time `nanoseconds` after the Unix epoch.
fn time(nanoseconds: i128) -> SystemTime {
    let nanoseconds = u64::try_from(nanoseconds).unwrap_or(0);
    UNIX_EPOCH + Duration::from_nanos(nanoseconds)
}

/// Returns whether `cache` gives `file`'s facts by its content id and not
/// by its stamp.
fn by_content_alone(cache: &impl Cache, file: &File) -> bool {
    cache.by_stamp(&file.path, &file.stamp).is_none()
        && cache.by_content(&file.content) == Some(file.facts.as_slice())
}

/// Asserts that the caches that `begun_at` gives, each for a run that
/// began at the time it is given and all sharing one store, trust a stamp
/// only once it is settled. A run that began at a time keeps three files:
/// one changed `SETTLED` before it began, one whose bytes were changed a
/// nanosecond later, and one whose record was. It checks that:
///
/// - the run writes the three files;
/// - a later run trusts the stamp of the file changed `SETTLED` before the
///   run that kept it began, the margin's edge;
/// - it trusts no stamp of a file whose bytes were changed within
///   `SETTLED` of that start, and gives its facts by content id alone;
/// - nor one of a file whose record was;
/// - a run that began as the settled file was changed trusts its stamp;
/// - a run that began a nanosecond before it trusts no stamp, one of the
///   future, and gives each file's facts by content id alone;
/// - a run that keeps the three as it read them, with the stamps that it
///   did not trust, writes them;
/// - the run after it trusts every stamp, now settled.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_trusts_a_stamp_only_once_settled<C: Caches>(begun_at: impl Fn(SystemTime) -> C) {
    let edge = KEPT - SETTLED;
    let settled = changed_at(file(1), edge, edge);
    let modified = changed_at(file(2), edge + 1, edge);
    let changed = changed_at(file(3), edge, edge + 1);
    let here = place("/settled", "/settled");
    let first = opened(&begun_at(time(KEPT)), &here, EXTRACTOR);
    for file in [&settled, &modified, &changed] {
        keep_made(&first, file);
    }
    assert_eq!(
        first.write(),
        Stored::Written,
        "the run writes the three files"
    );
    let later = opened(&begun_at(time(KEPT + 60 * SETTLED)), &here, EXTRACTOR);
    assert!(
        gives(&later, &settled),
        "a later run trusts the stamp of a file changed SETTLED before the run that kept it began"
    );
    assert!(
        by_content_alone(&later, &modified),
        "a later run trusts no stamp of a file whose bytes were changed within SETTLED of that start"
    );
    assert!(
        by_content_alone(&later, &changed),
        "a later run trusts no stamp of a file whose record was changed within SETTLED of that start"
    );
    let at_edge = opened(&begun_at(time(edge)), &here, EXTRACTOR);
    assert!(
        gives(&at_edge, &settled),
        "a run that began as the settled file was changed trusts its stamp"
    );
    let before = opened(&begun_at(time(edge - 1)), &here, EXTRACTOR);
    assert!(
        [&settled, &modified, &changed]
            .iter()
            .all(|file| by_content_alone(&before, file)),
        "a run that began before a file was changed trusts no stamp of the future"
    );
    for file in [&settled, &modified, &changed] {
        keep_as_read(&later, file);
    }
    assert_eq!(
        later.write(),
        Stored::Written,
        "a run that keeps the stamps that it did not trust, as it read them, writes them"
    );
    let after = opened(&begun_at(time(KEPT + 120 * SETTLED)), &here, EXTRACTOR);
    assert!(
        [&settled, &modified, &changed]
            .iter()
            .all(|file| gives(&after, file)),
        "the run after it trusts every stamp, now settled"
    );
}
