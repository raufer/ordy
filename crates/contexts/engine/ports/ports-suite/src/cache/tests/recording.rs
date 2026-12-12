// SPDX-License-Identifier: MIT OR Apache-2.0
//! The check of the recording of a run, held to the caches that lie: each
//! lie fails the check by the check's own words, and caches that do not
//! lie pass it.

use super::super::planted::{Lie, planted};
use super::super::recording::assert_keeps_a_recording_for_the_next_run;

/// A cache that says that it kept a recording and keeps none fails the check.
///
/// Scenario: a cache that says that it kept a recording, and keeps none, is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a recording kept is written, and the next run is given it as kept.
#[test]
#[should_panic(expected = "a recording kept is written, and the next run is given it as kept")]
fn a_cache_that_forgets_its_recording_fails_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::ForgetsRecordings));
}

/// A cache that keeps one recording for each repository, whichever tree is asked, fails the check.
///
/// Scenario: a cache that keeps one recording for each repository is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check panics, saying that another extractor, another tree and another repository are given none.
#[test]
#[should_panic(expected = "another extractor, another tree and another repository are given none")]
fn a_cache_that_keeps_one_recording_for_each_repository_fails_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::KeepsRecordingsByRepository));
}

/// A cache that keeps every extractor's recording as one fails the check.
///
/// Scenario: a cache that keeps one recording whatever the extractor is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check panics, saying that another extractor, another tree and another repository are given none.
#[test]
#[should_panic(expected = "another extractor, another tree and another repository are given none")]
fn a_cache_that_keeps_one_recording_for_every_extractor_fails_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::RecordingsOfAnyExtractor));
}

/// A cache that gives the recording kept whatever key it is asked by fails the check.
///
/// Scenario: a cache that gives its recording under any key is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a recording asked by another key is given none.
#[test]
#[should_panic(expected = "a recording asked by another key is given none")]
fn a_cache_that_gives_its_recording_under_any_key_fails_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::RecordingsOfAnyKey));
}

/// A cache that gives a recording of its own where no run kept one fails the check.
///
/// Scenario: a cache that gives a recording for a place that no run kept one for is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a place that no run kept a recording for gives none.
#[test]
#[should_panic(expected = "a place that no run kept a recording for gives none")]
fn a_cache_that_gives_a_recording_where_none_was_kept_fails_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::RecordingsWhereNoneWasKept));
}

/// A cache that keeps the first recording of a place, and none after it, fails the check.
///
/// Scenario: a cache that keeps no recording of a place once it holds one is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check panics, saying that a recording kept again takes the place of the first.
#[test]
#[should_panic(expected = "a recording kept again takes the place of the first")]
fn a_cache_that_keeps_the_first_recording_alone_fails_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::KeepsTheFirstRecording));
}

/// A cache that does not lie passes the check.
///
/// Scenario: a cache that lies in no way about recordings, one that forgets its folders, is held to keeping a recording for the next run.
///
/// Expected behavior:
/// - the check passes: a place that no run kept a recording for gives none, a recording kept is given back, other places, extractors and keys are given none, and a recording kept again takes the place of the first.
#[test]
fn a_cache_that_does_not_lie_about_recordings_passes_the_check() {
    assert_keeps_a_recording_for_the_next_run(&planted(Lie::ForgetsFolders));
}
