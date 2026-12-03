// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a cache, held to the suite of the cache.

use ordy_ports::MemoryCaches;
use ports_suite::cache::{
    assert_keeps_each_place_apart, assert_keeps_for_the_next_run, assert_keeps_from_threads,
};

/// The caches in memory keep what one run kept for the next run of the place, and nothing else.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping for the next run.
///
/// Expected behavior:
/// - a place that no run wrote gives nothing, and what a run keeps is not read back by that run;
/// - a run that kept something writes it, and the next run reads each file kept with its stamp by that stamp and by its content id;
/// - a file kept with no stamp is read by its content id alone, and a stamp that differs gives nothing;
/// - a run that keeps what it read, as it read it, writes nothing;
/// - a run that keeps less writes, and the next run reads only what it kept.
#[test]
fn the_caches_in_memory_keep_what_one_run_kept_for_the_next() {
    assert_keeps_for_the_next_run(&MemoryCaches::new());
}

/// The caches in memory keep each place, repository and extractor apart.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping of each place apart.
///
/// Expected behavior:
/// - a tree of another repository, and the same place for another extractor, read nothing of what was kept;
/// - another tree of the same repository, that no run wrote, reads the facts by their content ids, and no stamp;
/// - a third tree reads what the newest tree of the repository kept, and not what the first kept alone;
/// - the first tree still reads what it kept.
#[test]
fn the_caches_in_memory_keep_each_place_apart() {
    assert_keeps_each_place_apart(&MemoryCaches::new());
}

/// The caches in memory keep what several threads keep at once.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping from four threads at once.
///
/// Expected behavior:
/// - the run that kept from several threads writes;
/// - the next run reads every file that each thread kept.
#[test]
fn the_caches_in_memory_keep_what_several_threads_keep_at_once() {
    assert_keeps_from_threads(&MemoryCaches::new());
}
