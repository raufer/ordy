// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile: the value that a line carries, its committed schema, the bound of a list, and the reader.

use serde_json::{Value, json};

use super::{
    Cycles, Files, LISTED, Listed, PROFILE_SCHEMA, PROFILE_VERSION, Profile, ProfileError,
    Revision, Unread, WHEN, profile_schema,
};

/// The profile of the page's example, as one line.
const EXAMPLE: &str = r#"{"format_version":0,"producer":"ordy 0.1.0","revision":{"working":{}},"files":{"source":4,"test":1},"cycles":{"when":"at-import","count":2,"largest":{"size":3,"files":["billing/invoice.py","billing/ledger.py","billing/totals.py"],"truncated":false}},"unread":{"not_admitted":{"count":1,"files":["legacy/old.py"],"truncated":false},"capped":{"count":0,"files":[],"truncated":false},"missing_imports":2}}"#;

/// Returns `names` as owned paths, in the order given.
fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// Returns the profile that [`EXAMPLE`] states, field by field.
fn example() -> Profile {
    Profile {
        producer: "ordy 0.1.0".to_owned(),
        revision: Revision::Working,
        files: Files { source: 4, test: 1 },
        cycles: Cycles {
            count: 2,
            largest: Some(Listed::of(&paths(&[
                "billing/invoice.py",
                "billing/ledger.py",
                "billing/totals.py",
            ]))),
        },
        unread: Unread {
            not_admitted: Listed::of(&paths(&["legacy/old.py"])),
            capped: Listed::of(&[]),
            missing_imports: 2,
        },
    }
}

/// A change that a test makes to the example's profile.
type Plant = fn(&mut Value);

/// Returns [`EXAMPLE`] as JSON, changed by `plant`.
fn planted(plant: impl FnOnce(&mut Value)) -> Value {
    let mut value: Value = serde_json::from_str(EXAMPLE).unwrap();
    plant(&mut value);
    value
}

/// Returns whether `value` meets the committed schema of a profile.
fn meets(value: &Value) -> bool {
    let schema: Value = serde_json::from_str(PROFILE_SCHEMA).unwrap();
    jsonschema::validator_for(&schema).unwrap().is_valid(value)
}

/// A profile is written with its fields in the page's order, and meets its committed schema.
///
/// Scenario: a profile that `ordy 0.1.0` wrote of the files as they stand, of 4 source files and 1 test file, with 2 cycles whose largest has 3 files, one file that the grammar does not admit, none at a cap and 2 missing imports, is written as its value; so is the same profile with no cycle, read at the revision `3f3e5f9`.
///
/// Expected behavior:
/// - the first value is exactly the example's line: `format_version`, `producer`, `revision` as `working`, `files`, `cycles` with `when`, `count` and `largest`, then `unread`;
/// - the second states a count of 0, carries no `largest`, and states its revision as `fixed` with its id;
/// - both meet the committed schema of a profile.
#[test]
fn a_profile_is_written_with_its_fields_in_the_page_s_order_and_meets_its_schema() {
    let with_cycles = example();
    let mut without = example();
    without.cycles = Cycles {
        count: 0,
        largest: None,
    };
    without.revision = Revision::Fixed {
        id: "3f3e5f9".to_owned(),
    };

    assert_eq!(with_cycles.value().to_string(), EXAMPLE);
    assert_eq!(
        without.value()["cycles"].to_string(),
        r#"{"when":"at-import","count":0}"#
    );
    assert_eq!(
        without.value()["revision"].to_string(),
        r#"{"fixed":{"id":"3f3e5f9"}}"#
    );
    assert!(meets(&with_cycles.value()));
    assert!(meets(&without.value()));
}

/// The schema states the format `profile.v0`, holds the version and the point to their constants, and bounds each list at 100 paths.
///
/// Scenario: the schema that the code states is read, with the constants of the format.
///
/// Expected behavior:
/// - the version is `0`, the point `at-import`, and the bound of a list 100;
/// - the schema names the dialect of 2020-12 and states `profile.v0` as its `$id`;
/// - it holds `format_version` to the constant `0` and `cycles.when` to the constant `at-import`;
/// - the files of the largest cycle and of each list of what was not read are 100 paths at most, and the largest cycle's size is 2 at least.
#[test]
fn the_schema_states_the_format_its_constants_and_the_bound_of_each_list() {
    let schema = profile_schema();

    assert_eq!((PROFILE_VERSION, WHEN, LISTED), (0, "at-import", 100));
    assert_eq!(
        schema["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(schema["$id"], "profile.v0");
    assert_eq!(schema["properties"]["format_version"]["const"], 0);
    assert_eq!(
        schema["$defs"]["Cycles"]["properties"]["when"]["const"],
        "at-import"
    );
    for part in ["Largest", "Listed"] {
        assert_eq!(
            schema["$defs"][part]["properties"]["files"]["maxItems"], 100,
            "{part}"
        );
    }
    assert_eq!(
        schema["$defs"]["Largest"]["properties"]["size"]["minimum"],
        2
    );
}

/// The committed schema refuses a profile that lacks a field of the page, or gives one a value that the page does not.
///
/// Scenario: the example's profile is changed one way at a time: another version; no `files`; a count that is negative; a count that is text; another point; no `count` of the cycles; a largest cycle of one file; 101 paths in a list; a path that is empty; no `truncated`; each of the three of `unread` taken out, `missing_imports`, `not_admitted` and `capped`; no `producer`; a producer that is empty; no `revision`; a revision that names no state; a revision that names both; and a fixed revision with no `id`.
///
/// Expected behavior:
/// - the example as it is meets the schema;
/// - each of the nineteen changed profiles does not.
#[test]
fn the_committed_schema_refuses_a_profile_that_lacks_a_field_or_misstates_one() {
    let long: Vec<String> = (0..101).map(|number| format!("f{number}.py")).collect();
    let plants: [fn(&mut Value, &[String]); 19] = [
        |profile, _| profile["format_version"] = json!(1),
        |profile, _| {
            profile.as_object_mut().unwrap().remove("files");
        },
        |profile, _| profile["files"]["source"] = json!(-1),
        |profile, _| profile["files"]["test"] = json!("1"),
        |profile, _| profile["cycles"]["when"] = json!("loaded"),
        |profile, _| {
            profile["cycles"].as_object_mut().unwrap().remove("count");
        },
        |profile, _| profile["cycles"]["largest"]["size"] = json!(1),
        |profile, long| profile["unread"]["capped"]["files"] = json!(long),
        |profile, _| profile["unread"]["not_admitted"]["files"] = json!([""]),
        |profile, _| {
            let largest = &mut profile["cycles"]["largest"];
            largest.as_object_mut().unwrap().remove("truncated");
        },
        |profile, _| {
            let unread = profile["unread"].as_object_mut().unwrap();
            unread.remove("missing_imports");
        },
        |profile, _| {
            let unread = profile["unread"].as_object_mut().unwrap();
            unread.remove("not_admitted");
        },
        |profile, _| {
            let unread = profile["unread"].as_object_mut().unwrap();
            unread.remove("capped");
        },
        |profile, _| {
            profile.as_object_mut().unwrap().remove("producer");
        },
        |profile, _| profile["producer"] = json!(""),
        |profile, _| {
            profile.as_object_mut().unwrap().remove("revision");
        },
        |profile, _| profile["revision"] = json!({}),
        |profile, _| profile["revision"] = json!({ "working": {}, "fixed": { "id": "r1" } }),
        |profile, _| profile["revision"] = json!({ "fixed": {} }),
    ];

    assert!(meets(&planted(|_| {})));
    for (place, plant) in plants.iter().enumerate() {
        assert!(!meets(&planted(|profile| plant(profile, &long))), "{place}");
    }
}

/// No object of a profile is closed in the schema.
///
/// Scenario: the example's profile gains a field that the page does not list in the profile itself, in `revision`, in the object under `working`, in `files`, in `cycles`, in the largest cycle, in `unread` and in a list of what was not read, each alone; the schema's text is searched for the keyword that closes an object.
///
/// Expected behavior:
/// - each of the eight profiles meets the committed schema;
/// - the schema holds no `additionalProperties`.
#[test]
fn no_object_of_a_profile_is_closed_in_the_schema() {
    let places: [fn(&mut Value) -> &mut Value; 8] = [
        |profile| profile,
        |profile| &mut profile["revision"],
        |profile| &mut profile["revision"]["working"],
        |profile| &mut profile["files"],
        |profile| &mut profile["cycles"],
        |profile| &mut profile["cycles"]["largest"],
        |profile| &mut profile["unread"],
        |profile| &mut profile["unread"]["capped"],
    ];

    for (place, at) in places.iter().enumerate() {
        let grown = planted(|profile| at(profile)["later"] = json!({ "added": true }));
        assert!(meets(&grown), "{place}");
    }
    assert!(!PROFILE_SCHEMA.contains("additionalProperties"));
}

/// A list names its first 100 files in the order given, and is truncated only when it counts more.
///
/// Scenario: lists are made of no path, of 100 paths and of 101 paths, numbered in order.
///
/// Expected behavior:
/// - the list of none counts 0, names none and is not truncated;
/// - the list of 100 counts 100, names all 100 and is not truncated;
/// - the list of 101 counts 101, names the first 100, the last of them the hundredth given, and is truncated.
#[test]
fn a_list_names_its_first_100_files_and_is_truncated_only_when_it_counts_more() {
    let numbered: Vec<String> = (0..101).map(|number| format!("f{number:03}.py")).collect();

    let none = Listed::of(&[]);
    let full = Listed::of(&numbered[..100]);
    let over = Listed::of(&numbered);

    assert_eq!(
        (none.total(), none.files().len(), none.truncated()),
        (0, 0, false)
    );
    assert_eq!(
        (full.total(), full.files().len(), full.truncated()),
        (100, 100, false)
    );
    assert_eq!(
        (over.total(), over.files().len(), over.truncated()),
        (101, 100, true)
    );
    assert_eq!(over.files(), &numbered[..100]);
    assert_eq!(over.files().last(), Some(&"f099.py".to_owned()));
}

/// A reader reads back the profile that was written, and ignores a field that it does not know.
///
/// Scenario: the example's line is read; then the same line with a field added to the profile, to its revision, to `cycles` and to a list; then the value of a profile of the revision `3f3e5f9`, with no cycle and a truncated list of 150 files.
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
    let numbered: Vec<String> = (0..150).map(|number| format!("f{number:03}.py")).collect();
    let mut other = example();
    other.cycles = Cycles {
        count: 0,
        largest: None,
    };
    other.unread.capped = Listed::of(&numbered);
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

    for (place, (plant, at)) in plants.into_iter().enumerate() {
        let refused = Profile::read(&planted(plant)).unwrap_err();
        let ProfileError::Field { field, .. } = refused else {
            panic!("the change {place} is refused as {refused:?}");
        };
        assert_eq!(field, at, "{place}");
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
    let plants: [(Plant, &str); 12] = [
        (|profile| profile["files"] = json!(7), "files"),
        (
            |profile| profile["files"]["source"] = json!(-1),
            "files.source",
        ),
        (
            |profile| {
                profile["files"].as_object_mut().unwrap().remove("test");
            },
            "files.test",
        ),
        (
            |profile| {
                profile.as_object_mut().unwrap().remove("cycles");
            },
            "cycles",
        ),
        (
            |profile| profile["cycles"]["when"] = json!("loaded"),
            "cycles.when",
        ),
        (
            |profile| profile["cycles"]["count"] = json!("2"),
            "cycles.count",
        ),
        (|profile| profile["unread"] = json!([]), "unread"),
        (
            |profile| {
                let unread = profile["unread"].as_object_mut().unwrap();
                unread.remove("not_admitted");
            },
            "unread.not_admitted",
        ),
        (
            |profile| profile["unread"]["capped"] = json!(0),
            "unread.capped",
        ),
        (
            |profile| {
                let unread = profile["unread"].as_object_mut().unwrap();
                unread.remove("capped");
            },
            "unread.capped",
        ),
        (
            |profile| profile["unread"]["missing_imports"] = json!(2.5),
            "unread.missing_imports",
        ),
        (
            |profile| {
                let unread = profile["unread"].as_object_mut().unwrap();
                unread.remove("missing_imports");
            },
            "unread.missing_imports",
        ),
    ];

    for (plant, at) in plants {
        let refused = Profile::read(&planted(plant)).unwrap_err();
        let ProfileError::Field { field, .. } = refused else {
            panic!("`{at}` is refused as {refused:?}");
        };
        assert_eq!(field, at);
    }
    let text = Profile::read(&planted(|profile| profile["files"] = json!(7)))
        .unwrap_err()
        .to_string();
    assert_eq!(
        text,
        "The profile's `files` is not an object. Give the reader a profile of version 0."
    );
}

/// A reader refuses a list that does not hold together, and a largest cycle that does not fit the count.
///
/// Scenario: the example's profile is read with one part changed at a time: a list that says it is truncated and names every file; a list that names fewer files than it counts and says that it is not truncated; a list that counts 2 files, names one and says that it is truncated, where a list of 2 names both; a list that names more files than it counts; a list whose paths are not all texts; the largest cycle taken out while the count is 2; the count set to 0 while the largest cycle stands; and the largest cycle given the size 1 with one file.
///
/// Expected behavior:
/// - the five lists are refused at `unread.not_admitted`;
/// - the three profiles whose largest cycle does not fit are refused at `cycles.largest`.
#[test]
fn a_reader_refuses_a_list_that_does_not_hold_together_and_a_largest_cycle_that_does_not_fit() {
    let plants: [(Plant, &str); 8] = [
        (
            |profile| profile["unread"]["not_admitted"]["truncated"] = json!(true),
            "unread.not_admitted",
        ),
        (
            |profile| profile["unread"]["not_admitted"]["count"] = json!(2),
            "unread.not_admitted",
        ),
        (
            |profile| {
                profile["unread"]["not_admitted"]["count"] = json!(2);
                profile["unread"]["not_admitted"]["truncated"] = json!(true);
            },
            "unread.not_admitted",
        ),
        (
            |profile| profile["unread"]["not_admitted"]["count"] = json!(0),
            "unread.not_admitted",
        ),
        (
            |profile| profile["unread"]["not_admitted"]["files"] = json!([7]),
            "unread.not_admitted",
        ),
        (
            |profile| {
                profile["cycles"].as_object_mut().unwrap().remove("largest");
            },
            "cycles.largest",
        ),
        (
            |profile| profile["cycles"]["count"] = json!(0),
            "cycles.largest",
        ),
        (
            |profile| {
                profile["cycles"]["largest"]["size"] = json!(1);
                profile["cycles"]["largest"]["files"] = json!(["a.py"]);
            },
            "cycles.largest",
        ),
    ];

    for (place, (plant, at)) in plants.into_iter().enumerate() {
        let refused = Profile::read(&planted(plant)).unwrap_err();
        let ProfileError::Field { field, .. } = refused else {
            panic!("the change {place} is refused as {refused:?}");
        };
        assert_eq!(field, at, "{place}");
    }
}
