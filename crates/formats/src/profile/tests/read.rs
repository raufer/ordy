// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a profile: what it reads back, the version that it refuses, and each profile that does not hold together.

use serde_json::{Value, json};

use super::example::{Plant, example, planted, refused_at};
use crate::{Cycles, Listed, Profile, ProfileError, Revision};

/// Returns the paths `<stem>000.py` to the one numbered `count` less one, in order.
fn numbered(stem: &str, count: usize) -> Vec<String> {
    (0..count)
        .map(|number| format!("{stem}{number:03}.py"))
        .collect()
}

/// A reader reads back the profile that was written, and ignores a field that it does not know.
///
/// Scenario: the example's line is read; then the same line with a field added to the profile, to its revision, to `cycles` and to a list; then the value of a profile of the revision `3f3e5f9`, of 150 source files, with no cycle and a truncated list of 150 files.
///
/// Expected behavior:
/// - the example reads as the profile that it states;
/// - the line with the four added fields reads as the same profile;
/// - the profile of the fixed revision, with no cycle and the truncated list, reads back as it was written.
#[test]
fn a_reader_reads_back_the_profile_that_was_written_and_ignores_a_field_it_does_not_know() {
    let grown = planted(|profile| {
        profile["later"] = json!(1);
        profile["revision"]["later"] = json!(true);
        profile["cycles"]["later"] = json!([1]);
        profile["unread"]["capped"]["later"] = json!("x");
    });
    let mut other = example();
    other.files.source = 150;
    other.cycles = Cycles {
        count: 0,
        largest: None,
    };
    other.unread.capped = Listed::of(&numbered("f", 150));
    other.revision = Revision::Fixed {
        id: "3f3e5f9".to_owned(),
    };

    assert_eq!(Profile::read(&planted(|_| {})), Ok(example()));
    assert_eq!(Profile::read(&grown), Ok(example()));
    assert_eq!(Profile::read(&other.value()), Ok(other));
}

/// A reader refuses a format version that it does not know, before it reads any other field.
///
/// Scenario: the example's profile is read with the version `1`; with none; with the text `"0"`; with `0.0`; and with the version `1` while `files` is also no object. A value that is no object is read too.
///
/// Expected behavior:
/// - each of the five is refused for its version, with what the profile gave: `1`, `nothing`, `"0"`, `0.0` and `1`;
/// - the text of the first says both versions and which reader to use;
/// - the value that is no object is refused as no object.
#[test]
fn a_reader_refuses_a_format_version_that_it_does_not_know_before_any_other_field() {
    let unknown = |plant: Plant| Profile::read(&planted(plant)).unwrap_err();
    let refused = [
        unknown(|profile| profile["format_version"] = json!(1)),
        unknown(|profile| {
            profile.as_object_mut().unwrap().remove("format_version");
        }),
        unknown(|profile| profile["format_version"] = json!("0")),
        unknown(|profile| profile["format_version"] = json!(0.0)),
        unknown(|profile| {
            profile["format_version"] = json!(1);
            profile["files"] = json!(7);
        }),
    ];

    let found = ["1", "nothing", "\"0\"", "0.0", "1"].map(str::to_owned);
    assert_eq!(refused, found.map(ProfileError::UnknownVersion));
    assert_eq!(
        refused[0].to_string(),
        "The profile states `format_version` 1, and this reader reads version 0. Read the profile with a reader of its own version."
    );
    assert_eq!(Profile::read(&json!([1])), Err(ProfileError::NotAnObject));
}

/// A reader refuses a profile whose producer or whose revision does not hold what the page gives it.
///
/// Scenario: the example's profile is read with one field changed at a time: `producer` missing; `producer` empty; `revision` missing; `revision` naming no state; `revision` naming both states; and a fixed revision whose `id` is empty.
///
/// Expected behavior:
/// - the two profiles whose producer is missing or empty are refused at `producer`;
/// - the four whose revision names no state, both, or a fixed one with no id are refused at `revision`.
#[test]
fn a_reader_refuses_a_profile_whose_producer_or_revision_does_not_hold_what_the_page_gives_it() {
    let plants: [(Plant, &str); 6] = [
        (
            |profile| {
                profile.as_object_mut().unwrap().remove("producer");
            },
            "producer",
        ),
        (|profile| profile["producer"] = json!(""), "producer"),
        (
            |profile| {
                profile.as_object_mut().unwrap().remove("revision");
            },
            "revision",
        ),
        (|profile| profile["revision"] = json!({}), "revision"),
        (
            |profile| profile["revision"] = json!({ "working": {}, "fixed": { "id": "r1" } }),
            "revision",
        ),
        (
            |profile| profile["revision"] = json!({ "fixed": { "id": "" } }),
            "revision",
        ),
    ];

    for (plant, at) in plants {
        assert_eq!(refused_at(plant), Some(at));
    }
}

/// A reader refuses a profile at the first field that is missing or does not hold what the page gives it.
///
/// Scenario: the example's profile is read with one field changed at a time: `files` a number; `files.source` negative; `files.test` missing; `cycles` missing; `cycles.when` another point; `cycles.count` text; `unread` a list; `unread.not_admitted` missing; `unread.capped` a number; `unread.capped` missing; `unread.missing_imports` a fraction; `unread.missing_imports` missing.
///
/// Expected behavior:
/// - each is refused at the field that was changed, named by its path in the profile;
/// - the text of a refusal names the field, what was expected, and the version to give.
#[test]
fn a_reader_refuses_a_profile_at_the_first_field_that_does_not_hold_what_the_page_gives_it() {
    let lacking = |part: &'static str, field: &'static str| {
        move |profile: &mut Value| {
            let at = if part.is_empty() {
                profile
            } else {
                &mut profile[part]
            };
            at.as_object_mut().unwrap().remove(field);
        }
    };

    assert_eq!(
        refused_at(|profile| profile["files"] = json!(7)),
        Some("files")
    );
    assert_eq!(
        refused_at(|profile| profile["files"]["source"] = json!(-1)),
        Some("files.source")
    );
    assert_eq!(refused_at(lacking("files", "test")), Some("files.test"));
    assert_eq!(refused_at(lacking("", "cycles")), Some("cycles"));
    assert_eq!(
        refused_at(|profile| profile["cycles"]["when"] = json!("loaded")),
        Some("cycles.when")
    );
    assert_eq!(
        refused_at(|profile| profile["cycles"]["count"] = json!("2")),
        Some("cycles.count")
    );
    assert_eq!(
        refused_at(|profile| profile["unread"] = json!([])),
        Some("unread")
    );
    assert_eq!(
        refused_at(lacking("unread", "not_admitted")),
        Some("unread.not_admitted")
    );
    assert_eq!(
        refused_at(|profile| profile["unread"]["capped"] = json!(0)),
        Some("unread.capped")
    );
    assert_eq!(
        refused_at(lacking("unread", "capped")),
        Some("unread.capped")
    );
    assert_eq!(
        refused_at(|profile| profile["unread"]["missing_imports"] = json!(2.5)),
        Some("unread.missing_imports")
    );
    assert_eq!(
        refused_at(lacking("unread", "missing_imports")),
        Some("unread.missing_imports")
    );
    let text = Profile::read(&planted(|profile| profile["files"] = json!(7)))
        .unwrap_err()
        .to_string();
    assert_eq!(
        text,
        "The profile's `files` is not an object. Give the reader a profile of version 0."
    );
}

/// A reader refuses a list that does not name exactly its first paths, or that says otherwise of itself.
///
/// Scenario: the list of the files not admitted, which counts and names `legacy/old.py`, is read changed one way at a time: it says that it is truncated; its `total` is 2, with one path named; its `total` is 2 and it says that it is truncated; its `count` is 0, with one path named; it names two paths, with a `count` and a `total` of 1; its `total` is 0; and it names 101 paths, with a `count` and a `total` of 101.
///
/// Expected behavior:
/// - each of the seven is refused at `unread.not_admitted`: a list names exactly its first paths, as many as the lesser of its `total` and 100, `count` is how many it names, and `truncated` says whether `total` is more.
#[test]
fn a_reader_refuses_a_list_that_does_not_name_exactly_its_first_paths() {
    let plants: [Plant; 7] = [
        |profile| profile["unread"]["not_admitted"]["truncated"] = json!(true),
        |profile| profile["unread"]["not_admitted"]["total"] = json!(2),
        |profile| {
            profile["unread"]["not_admitted"]["total"] = json!(2);
            profile["unread"]["not_admitted"]["truncated"] = json!(true);
        },
        |profile| profile["unread"]["not_admitted"]["count"] = json!(0),
        |profile| profile["unread"]["not_admitted"]["files"] = json!(["a.py", "legacy/old.py"]),
        |profile| profile["unread"]["not_admitted"]["total"] = json!(0),
        |profile| {
            profile["files"]["source"] = json!(200);
            profile["unread"]["not_admitted"] = json!({
                "count": 101, "total": 101, "truncated": false, "files": numbered("n", 101)
            });
        },
    ];

    for (place, plant) in plants.into_iter().enumerate() {
        assert_eq!(refused_at(plant), Some("unread.not_admitted"), "{place}");
    }
}

/// A reader refuses a list whose paths are not texts, hold an empty one, or do not stand each once in the order of the paths.
///
/// Scenario: the example's profile is read with one list changed at a time: a path of the files not admitted that is a number; one that is empty; the largest cycle's three paths with the first two changed over; and the largest cycle naming its first path twice in place of its second.
///
/// Expected behavior:
/// - the two lists of files not admitted are refused at `unread.not_admitted`;
/// - the two lists of the largest cycle are refused at `cycles.largest`.
#[test]
fn a_reader_refuses_a_list_whose_paths_are_not_each_once_in_their_order() {
    let plants: [(Plant, &str); 4] = [
        (
            |profile| profile["unread"]["not_admitted"]["files"] = json!([7]),
            "unread.not_admitted",
        ),
        (
            |profile| profile["unread"]["not_admitted"]["files"] = json!([""]),
            "unread.not_admitted",
        ),
        (
            |profile| {
                profile["cycles"]["largest"]["files"] = json!([
                    "billing/ledger.py",
                    "billing/invoice.py",
                    "billing/totals.py"
                ]);
            },
            "cycles.largest",
        ),
        (
            |profile| {
                profile["cycles"]["largest"]["files"] = json!([
                    "billing/invoice.py",
                    "billing/invoice.py",
                    "billing/totals.py"
                ]);
            },
            "cycles.largest",
        ),
    ];

    for (plant, at) in plants {
        assert_eq!(refused_at(plant), Some(at));
    }
}

/// A reader refuses a largest cycle that does not fit the count of the cycles, and cycles that do not fit the source files.
///
/// Scenario: the example's profile, of 2 cycles whose largest holds 3 files among 6 source files, is read changed one way at a time: its largest cycle taken out; its count set to 0; its largest cycle given one file; its source files set to 4, where a cycle of 3 and another of 2 at least need 5; and its source files set to 5.
///
/// Expected behavior:
/// - the three profiles whose largest cycle does not fit the count, or holds one file, are refused at `cycles.largest`;
/// - the profile of 4 source files is refused at `cycles`;
/// - the profile of 5 source files is read.
#[test]
fn a_reader_refuses_a_largest_cycle_that_does_not_fit_the_count_or_the_source_files() {
    let plants: [(Plant, Option<&str>); 5] = [
        (
            |profile| {
                profile["cycles"].as_object_mut().unwrap().remove("largest");
            },
            Some("cycles.largest"),
        ),
        (
            |profile| profile["cycles"]["count"] = json!(0),
            Some("cycles.largest"),
        ),
        (
            |profile| {
                profile["cycles"]["largest"] = json!({
                    "count": 1, "total": 1, "truncated": false, "files": ["a.py"]
                });
            },
            Some("cycles.largest"),
        ),
        (
            |profile| profile["files"]["source"] = json!(4),
            Some("cycles"),
        ),
        (|profile| profile["files"]["source"] = json!(5), None),
    ];

    for (place, (plant, at)) in plants.into_iter().enumerate() {
        assert_eq!(refused_at(plant), at, "{place}");
    }
    let fits = planted(|profile| profile["files"]["source"] = json!(5));
    assert!(Profile::read(&fits).is_ok());
}

/// A reader refuses a list of unread files that counts more files than the graph holds.
///
/// Scenario: the example's profile, of 6 source files and 1 test file, is read with the files not admitted counted as 8, then the capped files counted as 8, each naming 8 paths; and then with the files not admitted counted as 7.
///
/// Expected behavior:
/// - the list of 8 files not admitted is refused at `unread.not_admitted`, and the list of 8 capped files at `unread.capped`;
/// - the list of 7, as many as the graph holds, is read.
#[test]
fn a_reader_refuses_a_list_of_unread_files_that_counts_more_than_the_graph_holds() {
    let listing = |count: usize| json!({ "count": count, "total": count, "truncated": false, "files": numbered("u", count) });

    let not_admitted = planted(|profile| profile["unread"]["not_admitted"] = listing(8));
    let capped = planted(|profile| profile["unread"]["capped"] = listing(8));
    let whole = planted(|profile| profile["unread"]["not_admitted"] = listing(7));

    let field = |value: &Value| match Profile::read(value) {
        Err(ProfileError::Field { field, .. }) => Some(field),
        Ok(_) | Err(ProfileError::NotAnObject | ProfileError::UnknownVersion(_)) => None,
    };
    assert_eq!(field(&not_admitted), Some("unread.not_admitted"));
    assert_eq!(field(&capped), Some("unread.capped"));
    assert!(Profile::read(&whole).is_ok());
}
