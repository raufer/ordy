// SPDX-License-Identifier: MIT OR Apache-2.0
//! The engine in memory, and what a question is asked of.

use super::{Asked, Engine, InMemory, Unanswered};
use crate::profile::{Files, Profile, Revision, Unread};

/// Returns a profile of `source` source files and nothing else.
fn of(source: u64) -> Profile {
    Profile::new(
        Revision::Working,
        Files { source, test: 0 },
        Vec::new(),
        Unread::default(),
    )
}

/// The engine in memory answers the profile that it was given for a folder, and the last one given.
///
/// Scenario: an engine in memory is given a profile for `.` and one for `src`, and then another for `src`; the profile of each folder is asked.
///
/// Expected behavior:
/// - the profile of `.` is the one given for it;
/// - the profile of `src` is the second one given for it.
#[test]
fn the_engine_in_memory_answers_the_profile_that_it_was_given_for_a_folder() {
    let engine = InMemory::new()
        .with_profile(".", of(1))
        .with_profile("src", of(2))
        .with_profile("src", of(3));

    assert_eq!(engine.profile(&Asked::at(".")), Ok(of(1)));
    assert_eq!(engine.profile(&Asked::at("src")), Ok(of(3)));
}

/// A folder that the engine in memory was given no answer for is not there.
///
/// Scenario: an engine in memory that holds `src` alone is asked the profile of `nope`, and one that holds nothing the profile of the current folder.
///
/// Expected behavior:
/// - each is unanswered for no such folder, with the folder as it was asked;
/// - the text of the first says that `nope` names no folder, and what to do.
#[test]
fn a_folder_that_the_engine_in_memory_was_given_no_answer_for_is_not_there() {
    let engine = InMemory::new().with_profile("src", of(1));

    let unanswered = engine.profile(&Asked::at("nope")).unwrap_err();

    assert_eq!(
        unanswered,
        Unanswered::NoSuchFolder {
            folder: "nope".to_owned()
        }
    );
    assert_eq!(
        InMemory::new().profile(&Asked::here()),
        Err(Unanswered::NoSuchFolder {
            folder: ".".to_owned()
        })
    );
    assert_eq!(
        unanswered.to_string(),
        "`nope` names no folder. Ask of a folder that is there."
    );
}

/// A question that names no folder is asked of the current one, and one that names a folder of that folder, whole and as it was given.
///
/// Scenario: the graph asked is made with no folder, with a path of 300 characters, and with a path that opens and ends with a space.
///
/// Expected behavior:
/// - the first is asked of `.`;
/// - the second is asked of the path as it was given, all 300 characters of it;
/// - the third is asked of the path with both its spaces.
#[test]
fn a_question_that_names_no_folder_is_asked_of_the_current_one() {
    let long = "a".repeat(300);

    assert_eq!(Asked::here().folder(), ".");
    assert_eq!(Asked::here(), Asked::at("."));
    assert_eq!(Asked::at(long.clone()).folder(), long);
    assert_eq!(Asked::at(" src ").folder(), " src ");
}
