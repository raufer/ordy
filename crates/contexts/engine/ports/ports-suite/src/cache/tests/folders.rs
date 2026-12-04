// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of the memory of a tree's folders, held to the caches that
//! lie: each lie fails the check by the check's own words, and caches that
//! do not lie pass every one.

use super::super::folders::{
    assert_keeps_folders_for_the_next_run, assert_reads_damaged_folders_as_nothing,
    assert_refuses_nothing_when_folders_are_not_written,
};
use super::super::planted::{Lie, planted};

/// A cache that says that it kept a memory of folders and keeps none fails the check.
///
/// Scenario: a cache that says that it kept a memory of folders, and keeps none, is held to keeping folders for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a memory kept is written, and the next run is given its bytes as kept.
#[test]
#[should_panic(expected = "a memory kept is written, and the next run is given its bytes as kept")]
fn a_cache_that_forgets_its_folders_fails_the_check() {
    assert_keeps_folders_for_the_next_run(&planted(Lie::ForgetsFolders));
}

/// A cache that keeps one memory of folders for each repository, whichever tree is asked, fails the check.
///
/// Scenario: a cache that keeps one memory of folders for each repository is held to keeping folders for the next run.
///
/// Expected behavior:
/// - the check panics, saying that another extractor, another tree and another repository are given none.
#[test]
#[should_panic(expected = "another extractor, another tree and another repository are given none")]
fn a_cache_that_keeps_one_memory_of_folders_for_each_repository_fails_the_check() {
    assert_keeps_folders_for_the_next_run(&planted(Lie::KeepsFoldersByRepository));
}

/// A cache that keeps every extractor's memory of folders as one fails the check.
///
/// Scenario: a cache that keeps one memory of folders whatever the extractor is held to keeping folders for the next run.
///
/// Expected behavior:
/// - the check panics, saying that another extractor, another tree and another repository are given none.
#[test]
#[should_panic(expected = "another extractor, another tree and another repository are given none")]
fn a_cache_that_keeps_one_memory_of_folders_for_every_extractor_fails_the_check() {
    assert_keeps_folders_for_the_next_run(&planted(Lie::FoldersOfAnyExtractor));
}

/// A cache that gives a memory of folders that was damaged fails the check.
///
/// Scenario: a cache that reads what was damaged is held to reading damaged folders as nothing.
///
/// Expected behavior:
/// - the check panics, saying that once damaged, the next run is given none.
#[test]
#[should_panic(expected = "once damaged, the next run is given none")]
fn a_cache_that_reads_a_damaged_memory_of_folders_fails_the_check() {
    let caches = planted(Lie::ReadsDamage);
    assert_reads_damaged_folders_as_nothing(&caches, || caches.damage());
}

/// A cache that writes no memory of folders once damaged fails the check.
///
/// Scenario: a cache that writes nothing once damaged is held to reading damaged folders as nothing.
///
/// Expected behavior:
/// - the check panics, saying that a memory kept again is given to the run after it.
#[test]
#[should_panic(expected = "a memory kept again is given to the run after it")]
fn a_cache_that_stays_damaged_fails_the_check_of_folders() {
    let caches = planted(Lie::StaysDamaged);
    assert_reads_damaged_folders_as_nothing(&caches, || caches.damage());
}

/// A cache that says that it wrote a memory of folders when it was closed to writing fails the check.
///
/// Scenario: a cache that says that it wrote when it was closed to writing is held to refusing nothing when folders are not written.
///
/// Expected behavior:
/// - the check panics, saying that once closed, a run that keeps another is told that it was not written, and why.
#[test]
#[should_panic(
    expected = "once closed, a run that keeps another is told that it was not written, and why"
)]
fn a_cache_that_says_folders_were_written_when_closed_fails_the_check() {
    let caches = planted(Lie::SaysWrittenWhenClosed);
    assert_refuses_nothing_when_folders_are_not_written(&caches, || caches.close());
}

/// A cache that drops the memories of folders kept when it was closed to writing fails the check.
///
/// Scenario: a cache that drops what was kept when it was closed to writing is held to refusing nothing when folders are not written.
///
/// Expected behavior:
/// - the check panics, saying that the next run is given the memory that the earlier run kept.
#[test]
#[should_panic(expected = "the next run is given the memory that the earlier run kept")]
fn a_cache_that_drops_its_folders_when_closed_fails_the_check() {
    let caches = planted(Lie::DropsWhenClosed);
    assert_refuses_nothing_when_folders_are_not_written(&caches, || caches.close());
}

/// A cache that does not lie passes every check of the memory of folders.
///
/// Scenario: caches that lie in no way are held to keeping folders for the next run, reading damaged folders as nothing and refusing nothing when folders are not written, each on caches of their own.
///
/// Expected behavior:
/// - a memory kept is given back to the next run of its place and extractor alone, and one kept later takes its place;
/// - a damaged memory is read as nothing, and written over;
/// - a store closed to writing refuses nothing, and the next run is given the memory that the earlier run kept.
#[test]
fn a_cache_that_does_not_lie_passes_every_check_of_folders() {
    assert_keeps_folders_for_the_next_run(&planted(Lie::None));
    let damaged = planted(Lie::None);
    assert_reads_damaged_folders_as_nothing(&damaged, || damaged.damage());
    let closed = planted(Lie::None);
    assert_refuses_nothing_when_folders_are_not_written(&closed, || closed.close());
}
