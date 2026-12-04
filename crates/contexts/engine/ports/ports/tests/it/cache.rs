// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a cache, held to the suite of the cache.

use ordy_ports::MemoryCaches;
use ports_suite::cache::{
    assert_keeps_a_graph_for_the_next_run, assert_keeps_each_place_apart,
    assert_keeps_folders_for_the_next_run, assert_keeps_for_the_next_run,
    assert_keeps_from_threads, assert_trusts_a_stamp_only_once_settled,
};

/// The caches in memory keep what one run kept for the next run of the place, and nothing else.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping for the next run.
///
/// Expected behavior:
/// - a place that no run wrote gives nothing, and what a run keeps is not read back by that run;
/// - a run that kept something writes it, and the next run reads each file kept with its stamp by that stamp and by its content id;
/// - a file kept with no stamp is read by its content id alone, and a stamp that differs, or kept for another path, gives nothing;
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

/// The caches in memory trust a stamp only once it is settled.
///
/// Scenario: caches in memory that hold nothing, given for runs that began at the times the suite states, are held to the suite's trusting a stamp only once settled.
///
/// Expected behavior:
/// - a later run trusts the stamp of a file changed SETTLED before the run that kept it began, and not one whose bytes or record were changed within SETTLED of it, which it gives by content id alone;
/// - a run that began as the settled file was changed trusts its stamp, and one that began a nanosecond before trusts no stamp of the future;
/// - a run that keeps the stamps that it did not trust, as it read them, writes them, and the run after it trusts every stamp.
#[test]
fn the_caches_in_memory_trust_a_stamp_only_once_settled() {
    let caches = MemoryCaches::new();
    assert_trusts_a_stamp_only_once_settled(|begun| caches.begun_at(begun));
}

/// The caches in memory keep a tree's graph for the next run of its place, under its key alone.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping of a graph for the next run.
///
/// Expected behavior:
/// - a place that no run kept a graph for gives none, and a graph kept is written and given back as kept;
/// - another context, another extractor, another tree and another repository are given none;
/// - a graph kept again, under the same key or another, takes the place of the first.
#[test]
fn the_caches_in_memory_keep_a_graph_for_the_next_run() {
    assert_keeps_a_graph_for_the_next_run(&MemoryCaches::new());
}

/// The caches in memory keep the memory of a tree's folders for the next run of its place and extractor alone.
///
/// Scenario: caches in memory that hold nothing are held to the suite's keeping of the memory of folders for the next run.
///
/// Expected behavior:
/// - a place that no run kept a memory for gives none, and a memory kept is written and given back as kept;
/// - another extractor, another tree of the repository and another repository are each given none;
/// - a memory kept again takes the place of the first.
#[test]
fn the_caches_in_memory_keep_the_memory_of_folders_for_the_next_run() {
    assert_keeps_folders_for_the_next_run(&MemoryCaches::new());
}
