// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of a cache whose store the outside can damage or close to
//! writing: what cannot be read is read as nothing kept, and a write that
//! fails refuses nothing. Each panics where the cache fails it, and its doc
//! lists what it checks, which a test that calls it lists as its outcomes.

use ports::{Cache, Caches, Stored};

use super::kept::{EXTRACTOR, file, gives, gives_nothing, keep_made, opened, place};

/// Asserts that what `caches` kept, once `damage` has damaged it, is read
/// as nothing kept, and that a run writes over it. It checks that:
///
/// - a run keeps two files and writes them;
/// - once damaged, the next run reads neither file, by its stamp or by
///   its content id;
/// - that run keeps one file again and writes it;
/// - the run after it reads that file.
///
/// `damage` is the adapter's own: a byte changed, the store cut short, or
/// a file of another version or of no cache in its place.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_reads_damage_as_nothing(caches: &impl Caches, damage: impl FnOnce()) {
    let (here, one, two) = (place("/damaged", "/damaged"), file(1), file(2));
    let first = opened(caches, &here, EXTRACTOR);
    keep_made(&first, &one);
    keep_made(&first, &two);
    assert_eq!(
        first.write(),
        Stored::Written,
        "a run keeps two files and writes them"
    );
    damage();
    let second = opened(caches, &here, EXTRACTOR);
    assert!(
        gives_nothing(&second, &one) && gives_nothing(&second, &two),
        "once damaged, the next run reads neither file"
    );
    keep_made(&second, &one);
    assert_eq!(
        second.write(),
        Stored::Written,
        "the run keeps one file again and writes it"
    );
    assert!(
        gives(&opened(caches, &here, EXTRACTOR), &one),
        "the run after it reads that file"
    );
}

/// Asserts that a run whose cache `close` has closed to writing refuses
/// nothing, and that the next run reads what an earlier run kept. It
/// checks that:
///
/// - a run keeps a file and writes it;
/// - once closed, a run that keeps another file is told that it was not
///   written, and why;
/// - the next run reads the file that the earlier run kept, and not the
///   other.
///
/// `close` is the adapter's own, such as a folder that may not be
/// written.
///
/// # Panics
///
/// Where the cache fails one of these.
pub fn assert_refuses_nothing_when_not_written(caches: &impl Caches, close: impl FnOnce()) {
    let (here, one, two) = (place("/closed", "/closed"), file(1), file(2));
    let first = opened(caches, &here, EXTRACTOR);
    keep_made(&first, &one);
    assert_eq!(
        first.write(),
        Stored::Written,
        "a run keeps a file and writes it"
    );
    close();
    let second = opened(caches, &here, EXTRACTOR);
    keep_made(&second, &one);
    keep_made(&second, &two);
    assert!(
        matches!(second.write(), Stored::NotWritten(why) if !why.is_empty()),
        "once closed, a run is told that it was not written, and why"
    );
    let third = opened(caches, &here, EXTRACTOR);
    assert!(
        gives(&third, &one) && gives_nothing(&third, &two),
        "the next run reads the file that the earlier run kept, and not the other"
    );
}
