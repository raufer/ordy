// SPDX-License-Identifier: MIT OR Apache-2.0
//! The two totals of the standard library, as they are written and as a reader reads them and refuses them, with the counts of the imports that go together (10.9 and 2.10 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use super::example::{example, meets, package, planted, refused_at};
use crate::{Bounded, Package, Profile, StandardLibrary};

/// The two totals, by their path in a profile.
const FIELD: &str = "imports.external.standard_library";

/// Returns a change of the example's profile that gives it `names` as its packages, a list that names every one of them, and `packages` and `statements` as the two totals of the standard library.
fn counting(names: Value, packages: u64, statements: u64) -> impl FnOnce(&mut Value) {
    move |profile: &mut Value| {
        let count = names.as_array().map_or(0, Vec::len);
        profile["imports"]["external"]["packages"] =
            json!({ "count": count, "total": count, "truncated": false, "names": names });
        profile["imports"]["external"]["standard_library"] =
            json!({ "packages": packages, "statements": statements });
    }
}

/// Returns the package `name` of the standard library, named by `statements` statements, as a line writes one.
fn of_the_library(name: &str, statements: u64) -> Value {
    let mut marked = package(name, statements);
    marked["standard_library"] = json!(true);
    marked
}

/// The two totals of the standard library are written under the external imports, after the list of packages, and read back as they were written.
///
/// Scenario: the example's profile, of 5 statements into external packages, is given the packages `os`, of the standard library, by 3 statements, and `requests`, which is not, by 2, with one package and 3 statements counted for the standard library; it is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - `external` holds `statements`, `packages` and `standard_library`, in that order;
/// - `standard_library` is exactly `{"packages":1,"statements":3}`;
/// - the value meets the committed schema;
/// - the value reads back as the profile.
#[test]
fn the_totals_of_the_standard_library_are_written_and_read_back() {
    let named = |name: &str, statements: u64, standard_library: bool| Package {
        name: name.to_owned(),
        statements,
        standard_library,
    };
    let mut profile = example();
    profile.imports.external.packages =
        Bounded::of(vec![named("os", 3, true), named("requests", 2, false)]);
    profile.imports.external.standard_library = StandardLibrary {
        packages: 1,
        statements: 3,
    };

    let value = profile.value();

    let external = &value["imports"]["external"];
    let keys: Vec<&String> = external.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["statements", "packages", "standard_library"]);
    assert_eq!(
        external["standard_library"].to_string(),
        r#"{"packages":1,"statements":3}"#
    );
    assert!(meets(&value), "{value}");
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// A reader refuses totals of the standard library that the packages cannot hold, where the list names every package.
///
/// Scenario: the example's profile, of 5 statements, is read with the packages `os` by 3 and `sys` by 2, both of the standard library, and `requests` by 1, and with the two totals given one pair at a time: 2 packages and 3 statements; 2 and 5; 2 and 4; 1 and 3; 3 and 3; 2 and 2; 2 and 6; 2 and 0; and 0 and 3. Then it is read as of 9 statements, with 2 packages and 6 statements.
///
/// Expected behavior:
/// - the first three are read: the statements are as many as name the package that the most name, as many as name the two together, or between the two;
/// - one package where the list marks two, and three where it marks two and names every package, are refused at `imports.external.standard_library`;
/// - so are 2 statements, fewer than name `os`; 6, more than the 5 that name any package; and either total `0` beside the other;
/// - and so are 6 statements of 9, more than the 5 that name the two marked packages together.
#[test]
fn a_reader_refuses_totals_that_the_packages_cannot_hold() {
    let names = || {
        json!([
            of_the_library("os", 3),
            of_the_library("sys", 2),
            package("requests", 1)
        ])
    };
    let read = |packages: u64, statements: u64| {
        Profile::read(&planted(counting(names(), packages, statements))).is_ok()
    };
    let refused =
        |packages: u64, statements: u64| refused_at(counting(names(), packages, statements));

    let held = [read(2, 3), read(2, 5), read(2, 4)];
    let packages = [refused(1, 3), refused(3, 3)];
    let statements = [refused(2, 2), refused(2, 6), refused(2, 0), refused(0, 3)];

    let together = refused_at(|profile| {
        counting(names(), 2, 6)(profile);
        profile["imports"]["external"]["statements"] = json!(9);
    });

    assert_eq!(held, [true; 3]);
    assert_eq!(packages, [Some(FIELD); 2]);
    assert_eq!(statements, [Some(FIELD); 4]);
    assert_eq!(together, Some(FIELD));
}

/// Where the list of packages is truncated, a reader holds the totals to the packages that it names from below, and lets them count the packages that it does not name.
///
/// Scenario: the example's profile is read with 300 statements into 103 packages, of which the list names the first 100: `os`, of the standard library, by 3 statements, and `p001` to `p099`, each by 2; and with the two totals given one pair at a time: 1 package and 3 statements; 4 and 6; 4 and 300; 5 and 6; 0 and 0; 4 and 2; and 4 and 301. Then it is read with `os` not marked, so that the list marks none, and the pairs 0 and 3, and 2 and 0.
///
/// Expected behavior:
/// - the first three are read: the three packages that the list does not name may each be of the standard library, and their statements are not held to those of the packages named;
/// - 5 packages, more than the one marked and the three not named, are refused at `imports.external.standard_library`;
/// - so are no package, where the list marks one; 2 statements, fewer than name `os`; and 301, more than name any package;
/// - where the list marks none, statements with no package, and packages with no statement, are each refused there.
#[test]
fn a_truncated_list_of_packages_holds_the_totals_from_below() {
    let plant = |packages: u64, statements: u64| {
        move |profile: &mut Value| {
            let names: Vec<Value> = std::iter::once(of_the_library("os", 3))
                .chain((1..100).map(|at| package(&format!("p{at:03}"), 2)))
                .collect();
            profile["imports"]["external"]["statements"] = json!(300);
            profile["imports"]["external"]["packages"] =
                json!({ "count": 100, "total": 103, "truncated": true, "names": names });
            profile["imports"]["external"]["standard_library"] =
                json!({ "packages": packages, "statements": statements });
        }
    };
    let read = |packages: u64, statements: u64| {
        Profile::read(&planted(plant(packages, statements))).is_ok()
    };
    let refused = |packages: u64, statements: u64| refused_at(plant(packages, statements));

    let held = [read(1, 3), read(4, 6), read(4, 300)];
    let refusals = [refused(5, 6), refused(0, 0), refused(4, 2), refused(4, 301)];

    let unmarked = |packages: u64, statements: u64| {
        refused_at(move |profile| {
            plant(packages, statements)(profile);
            profile["imports"]["external"]["packages"]["names"][0]["standard_library"] =
                json!(false);
        })
    };
    let pairs = [unmarked(0, 3), unmarked(2, 0)];

    assert_eq!(held, [true; 3]);
    assert_eq!(refusals, [Some(FIELD); 4]);
    assert_eq!(pairs, [Some(FIELD); 2]);
}

/// Returns the two totals of the example's profile, to change.
fn library(profile: &mut Value) -> &mut serde_json::Map<String, Value> {
    profile["imports"]["external"]["standard_library"]
        .as_object_mut()
        .unwrap()
}

/// A reader refuses a profile that lacks the two totals or one of them, or that writes one as anything but a whole number, and the committed schema refuses each too.
///
/// Scenario: the example's profile is read, and held to the committed schema, with its `standard_library` changed one way at a time: taken out; without `packages`; without `statements`; and with `packages` as the text `0`.
///
/// Expected behavior:
/// - the first is refused at `imports.external.standard_library`, the second and the fourth at its `packages`, and the third at its `statements`;
/// - none of the four meets the committed schema.
#[test]
fn a_reader_refuses_a_profile_without_the_totals_of_the_standard_library() {
    let changed = [
        planted(|profile| {
            let external = profile["imports"]["external"].as_object_mut().unwrap();
            external.remove("standard_library");
        }),
        planted(|profile| {
            library(profile).remove("packages");
        }),
        planted(|profile| {
            library(profile).remove("statements");
        }),
        planted(|profile| {
            library(profile).insert("packages".to_owned(), json!("0"));
        }),
    ];

    let refused = changed.each_ref().map(super::example::refused_in);

    assert_eq!(
        refused,
        [
            Some(FIELD),
            Some("imports.external.standard_library.packages"),
            Some("imports.external.standard_library.statements"),
            Some("imports.external.standard_library.packages"),
        ]
    );
    assert_eq!(changed.each_ref().map(meets), [false; 4]);
}

/// A reader refuses statements that name an external package where there is no package, a package where no statement names one, and the same of the missing imports.
///
/// Scenario: the example's profile, of 5 statements into two packages and of one statement that writes two missing imports, is read with a count changed one way at a time: no package in the list, its 5 statements left; no statement into external packages, its packages left; no statement that writes a missing import, its 2 missing imports left; and no missing import, its one statement left.
///
/// Expected behavior:
/// - the first is refused at `imports.external`;
/// - the second is refused at `imports.external.packages`, each package being named by more statements than there are;
/// - the third and the fourth are refused at `imports.missing`.
#[test]
fn a_reader_refuses_a_count_of_statements_that_names_nothing() {
    let unnamed = refused_at(counting(json!([]), 0, 0));
    let unstated = refused_at(|profile| profile["imports"]["external"]["statements"] = json!(0));
    let unwritten = refused_at(|profile| profile["imports"]["missing"]["statements"] = json!(0));
    let nameless = refused_at(|profile| profile["imports"]["missing"]["names"] = json!(0));

    assert_eq!(unnamed, Some("imports.external"));
    assert_eq!(unstated, Some("imports.external.packages"));
    assert_eq!([unwritten, nameless], [Some("imports.missing"); 2]);
}
