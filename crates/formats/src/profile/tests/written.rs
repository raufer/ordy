// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value that a line carries, and the committed schema of a profile.

use serde_json::{Value, json};

use super::example::{EXAMPLE, Plant, example, meets, planted, refused_at};
use crate::{Cycles, LISTED, PROFILE_SCHEMA, PROFILE_VERSION, Revision, WHEN, profile_schema};

/// A profile is written with its fields in the page's order, and meets its committed schema.
///
/// Scenario: a profile that `ordy 0.1.0` wrote of the files as they stand, of 6 source files and 1 test file, with 2 cycles whose largest has 3 files, one file that the grammar does not admit, none at a cap, 2 missing imports, one link left out and one `pyproject.toml` whose statement of roots was not read, is written as its value; so is the same profile with no cycle, read at the revision `3f3e5f9`.
///
/// Expected behavior:
/// - the first value is exactly the example's line: `format_version`, `producer`, `revision` as `working`, `files`, `cycles` with `when`, `count` and `largest`, then `unread`, with `left_out` and then `stated_roots` last, each list as `count`, `total`, `truncated` and `files`;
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
/// - the files of the largest cycle, of each list of what was not read, of each list of what was left out and of the list of statements of roots that were not read are 100 paths at most, their `count` 100 at most, and the largest cycle's `total` is 2 at least.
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
    for part in ["Largest", "Listed", "Entries", "Statements"] {
        let properties = &schema["$defs"][part]["properties"];
        assert_eq!(properties["files"]["maxItems"], 100, "{part}");
        assert_eq!(properties["count"]["maximum"], 100, "{part}");
    }
    assert_eq!(
        schema["$defs"]["Largest"]["properties"]["total"]["minimum"],
        2
    );
}

/// The committed schema refuses a profile that lacks a field of the page.
///
/// Scenario: the example's profile loses one field at a time: `producer`; `revision`; `files`; the `count` of the cycles; and, of the largest cycle, of a list of what was not read, of `unread`, of `left_out` and of `stated_roots`, each field in turn.
///
/// Expected behavior:
/// - the example as it is meets the schema;
/// - each of the twenty-four profiles that lack a field does not.
#[test]
fn the_committed_schema_refuses_a_profile_that_lacks_a_field_of_the_page() {
    let lacking: [(&[&str], &str); 24] = [
        (&[], "producer"),
        (&[], "revision"),
        (&[], "files"),
        (&["cycles"], "count"),
        (&["cycles", "largest"], "count"),
        (&["cycles", "largest"], "total"),
        (&["cycles", "largest"], "truncated"),
        (&["cycles", "largest"], "files"),
        (&["unread", "capped"], "count"),
        (&["unread", "capped"], "total"),
        (&["unread", "capped"], "truncated"),
        (&["unread", "capped"], "files"),
        (&["unread"], "missing_imports"),
        (&["unread"], "not_admitted"),
        (&["unread"], "capped"),
        (&["unread"], "left_out"),
        (&["unread", "left_out"], "links"),
        (&["unread", "left_out"], "nested"),
        (&["unread", "left_out"], "not_text"),
        (&["unread"], "stated_roots"),
        (&["unread", "stated_roots"], "count"),
        (&["unread", "stated_roots"], "total"),
        (&["unread", "stated_roots"], "truncated"),
        (&["unread", "stated_roots"], "files"),
    ];

    assert!(meets(&planted(|_| {})));
    for (place, field) in lacking {
        let without = planted(|profile| {
            let part = place.iter().fold(profile, |part, key| &mut part[*key]);
            part.as_object_mut().unwrap().remove(field);
        });
        assert!(!meets(&without), "{place:?} without `{field}`");
    }
}

/// The committed schema refuses a profile that gives a field a value that the page does not.
///
/// Scenario: the example's profile is changed one way at a time: another version; a count that is negative; a count that is text; another point; a largest cycle of one file; 101 paths in a list; a list that says it names 101; a path that is empty; a producer that is empty, that is the program's name alone, that ends at its space, that names another program, and whose version holds a space; a revision that names no state; a revision that names both; a revision that names the working state beside a `fixed` that is null; and a fixed revision with no `id`.
///
/// Expected behavior:
/// - each of the seventeen changed profiles does not meet the schema.
#[test]
fn the_committed_schema_refuses_a_profile_that_misstates_a_field() {
    let long: Vec<String> = (0..101).map(|number| format!("f{number:03}.py")).collect();
    let plants: [fn(&mut Value, &[String]); 17] = [
        |profile, _| profile["format_version"] = json!(1),
        |profile, _| profile["files"]["source"] = json!(-1),
        |profile, _| profile["files"]["test"] = json!("1"),
        |profile, _| profile["cycles"]["when"] = json!("loaded"),
        |profile, _| profile["cycles"]["largest"]["total"] = json!(1),
        |profile, long| profile["unread"]["capped"]["files"] = json!(long),
        |profile, _| profile["unread"]["capped"]["count"] = json!(101),
        |profile, _| profile["unread"]["not_admitted"]["files"] = json!([""]),
        |profile, _| profile["producer"] = json!(""),
        |profile, _| profile["producer"] = json!("ordy"),
        |profile, _| profile["producer"] = json!("ordy "),
        |profile, _| profile["producer"] = json!("other 0.1.0"),
        |profile, _| profile["producer"] = json!("ordy 0.1.0 dirty"),
        |profile, _| profile["revision"] = json!({}),
        |profile, _| profile["revision"] = json!({ "working": {}, "fixed": { "id": "r1" } }),
        |profile, _| profile["revision"] = json!({ "working": {}, "fixed": null }),
        |profile, _| profile["revision"] = json!({ "fixed": {} }),
    ];

    for (place, plant) in plants.iter().enumerate() {
        assert!(!meets(&planted(|profile| plant(profile, &long))), "{place}");
    }
}

/// The committed schema holds the largest cycle to the count: none where there is no cycle, and one where there is.
///
/// Scenario: the example's profile, of 2 cycles, is given a count of 0 while its largest cycle stands; it loses its largest cycle while the count is 2; and it is given a count of 0 with no largest cycle.
///
/// Expected behavior:
/// - the profile of no cycle that carries a largest one does not meet the schema;
/// - the profile of 2 cycles that carries no largest one does not meet it;
/// - the profile of no cycle and no largest one meets it.
#[test]
fn the_committed_schema_holds_the_largest_cycle_to_the_count() {
    let none_with_largest = planted(|profile| profile["cycles"]["count"] = json!(0));
    let two_without = planted(|profile| {
        profile["cycles"].as_object_mut().unwrap().remove("largest");
    });
    let none = planted(|profile| {
        profile["cycles"]["count"] = json!(0);
        profile["cycles"].as_object_mut().unwrap().remove("largest");
    });

    assert!(!meets(&none_with_largest));
    assert!(!meets(&two_without));
    assert!(meets(&none));
}

/// A count written with a fraction meets the schema, which compares numbers by value, and the reader refuses it.
///
/// Scenario: the example's profile is written with one count at a time as the same number with a fraction of zero: the source files as `6.0`, the cycles as `2.0`, the largest cycle's `total` as `3.0`, the `count` of a list as `1.0`, and the missing imports as `2.0`.
///
/// Expected behavior:
/// - each of the five profiles meets the committed schema;
/// - the reader refuses each at the field that holds the count: `files.source`, `cycles.count`, `cycles.largest`, `unread.not_admitted` and `unread.missing_imports`.
#[test]
fn a_count_written_with_a_fraction_meets_the_schema_and_the_reader_refuses_it() {
    let plants: [(Plant, &str); 5] = [
        (
            |profile| profile["files"]["source"] = json!(6.0),
            "files.source",
        ),
        (
            |profile| profile["cycles"]["count"] = json!(2.0),
            "cycles.count",
        ),
        (
            |profile| profile["cycles"]["largest"]["total"] = json!(3.0),
            "cycles.largest",
        ),
        (
            |profile| profile["unread"]["not_admitted"]["count"] = json!(1.0),
            "unread.not_admitted",
        ),
        (
            |profile| profile["unread"]["missing_imports"] = json!(2.0),
            "unread.missing_imports",
        ),
    ];

    for (plant, at) in plants {
        assert!(meets(&planted(plant)), "{at}");
        assert_eq!(refused_at(plant), Some(at));
    }
}

/// No object of a profile is closed in the schema.
///
/// Scenario: the example's profile gains a field that the page does not list in the profile itself, in `revision`, in the object under `working`, in `files`, in `cycles`, in the largest cycle, in `unread`, in a list of what was not read, in `left_out`, in a list of what was left out and in `stated_roots`, each alone; the schema's text is searched for the keyword that closes an object.
///
/// Expected behavior:
/// - each of the eleven profiles meets the committed schema;
/// - the schema holds no `additionalProperties`.
#[test]
fn no_object_of_a_profile_is_closed_in_the_schema() {
    let places: [fn(&mut Value) -> &mut Value; 11] = [
        |profile| profile,
        |profile| &mut profile["revision"],
        |profile| &mut profile["revision"]["working"],
        |profile| &mut profile["files"],
        |profile| &mut profile["cycles"],
        |profile| &mut profile["cycles"]["largest"],
        |profile| &mut profile["unread"],
        |profile| &mut profile["unread"]["capped"],
        |profile| &mut profile["unread"]["left_out"],
        |profile| &mut profile["unread"]["left_out"]["not_text"],
        |profile| &mut profile["unread"]["stated_roots"],
    ];

    for (place, at) in places.iter().enumerate() {
        let grown = planted(|profile| at(profile)["later"] = json!({ "added": true }));
        assert!(meets(&grown), "{place}");
    }
    assert!(!PROFILE_SCHEMA.contains("additionalProperties"));
}
