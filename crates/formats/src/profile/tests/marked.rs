// SPDX-License-Identifier: MIT OR Apache-2.0
//! Whether a package is of the standard library: the mark as a profile writes it, as the committed schema holds it, and as a reader reads it.

use serde_json::{Value, json};

use super::example::{example, meets, package, planted, refused_at};
use crate::{Bounded, Package, Profile, StandardLibrary};

/// Returns a change of the example's profile that gives it `names` as its list of two packages.
fn names(names: Value) -> impl FnOnce(&mut Value) {
    move |profile: &mut Value| {
        profile["imports"]["external"]["packages"]["names"] = names;
    }
}

/// Returns a change of the example's profile that gives its first package `mark` as its `standard_library`.
fn marked(mark: Value) -> impl FnOnce(&mut Value) {
    move |profile: &mut Value| {
        profile["imports"]["external"]["packages"]["names"][0]["standard_library"] = mark;
    }
}

/// A package is written with whether it is of the standard library after its count, and reads back as it was written.
///
/// Scenario: the example's profile, of 5 statements into external packages, is given the two packages `os`, of the standard library, named by 3 statements, and `requests`, which is not, named by 2, with one package and 3 statements counted for the standard library; it is written as its value, and the value is read.
///
/// Expected behavior:
/// - the list of packages is exactly the value below: each package as `name`, `statements` and `standard_library`, `true` for `os` and `false` for `requests`;
/// - the value meets the committed schema;
/// - the value reads back as the profile, `os` of the standard library and `requests` not.
#[test]
fn a_package_is_written_with_its_mark_after_its_count_and_reads_back() {
    let mut profile = example();
    profile.imports.external.packages = Bounded::of(vec![
        Package {
            name: "os".to_owned(),
            statements: 3,
            standard_library: true,
        },
        Package {
            name: "requests".to_owned(),
            statements: 2,
            standard_library: false,
        },
    ]);
    profile.imports.external.standard_library = StandardLibrary {
        packages: 1,
        statements: 3,
    };

    let value = profile.value();

    assert_eq!(
        value["imports"]["external"]["packages"].to_string(),
        r#"{"count":2,"total":2,"truncated":false,"names":[{"name":"os","statements":3,"standard_library":true},{"name":"requests","statements":2,"standard_library":false}]}"#
    );
    assert!(meets(&value));
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// The committed schema takes a package's mark as `true` or `false`, and nothing else.
///
/// Scenario: the example's profile, whose first package is `requests`, is held to the committed schema with that package's `standard_library` changed one way at a time: `true`; `false`; the text `true`; the number 1; and `null`.
///
/// Expected behavior:
/// - the profile meets the schema with `true` and with `false`;
/// - it does not with the text, with the number or with `null`.
#[test]
fn the_committed_schema_takes_a_package_s_mark_as_true_or_false_alone() {
    assert!(meets(&planted(marked(json!(true)))));
    assert!(meets(&planted(marked(json!(false)))));
    for other in [json!("true"), json!(1), Value::Null] {
        assert!(!meets(&planted(marked(other.clone()))), "{other}");
    }
}

/// A reader refuses a package that does not say whether it is of the standard library.
///
/// Scenario: the example's profile, whose first package is `requests`, with `standard_library` `false`, is read as it is, and then with that package's `standard_library` changed one way at a time: taken out; the text `true`; the number 1; and `null`.
///
/// Expected behavior:
/// - the example as it is is read;
/// - each of the four changed profiles is refused at `imports.external.packages`.
#[test]
fn a_reader_refuses_a_package_that_does_not_say_whether_it_is_of_the_standard_library() {
    let lacking = |profile: &mut Value| {
        profile["imports"]["external"]["packages"]["names"][0]
            .as_object_mut()
            .map(|package| package.remove("standard_library"));
    };

    assert_eq!(Profile::read(&planted(|_| {})), Ok(example()));
    assert_eq!(refused_at(lacking), Some("imports.external.packages"));
    for other in [json!("true"), json!(1), Value::Null] {
        assert_eq!(
            refused_at(marked(other.clone())),
            Some("imports.external.packages"),
            "{other}"
        );
    }
}

/// A reader holds the packages to the order of their counts and their names, whichever are of the standard library.
///
/// Scenario: the example's profile, of 5 statements into external packages, is read with its two packages changed one way at a time, `os` always of the standard library and `requests` never: `os` by 3 before `requests` by 2; `requests` by 3 before `os` by 2; `os` by 2 before `requests` by 2, in the order of their names; `requests` by 2 before `os` by 2; and `requests` by 2 before `os` by 3. Each of the first three counts one package of the standard library, named by as many statements as name `os`.
///
/// Expected behavior:
/// - the first three are read, the package of the standard library first or second as its count and its name put it;
/// - the last two are refused at `imports.external.packages`: the mark moves no package before one of a name that comes first, or before one that more statements name.
#[test]
fn a_reader_holds_the_packages_to_their_order_whichever_are_of_the_standard_library() {
    let os = |statements: u64| {
        let mut os = package("os", statements);
        os["standard_library"] = json!(true);
        os
    };
    let requests = |statements: u64| package("requests", statements);

    let ordered = [
        (json!([os(3), requests(2)]), 3),
        (json!([requests(3), os(2)]), 2),
        (json!([os(2), requests(2)]), 2),
    ];
    let disordered = [json!([requests(2), os(2)]), json!([requests(2), os(3)])];

    for (list, named) in ordered {
        let read = Profile::read(&planted(|profile| {
            names(list.clone())(profile);
            profile["imports"]["external"]["standard_library"] =
                json!({ "packages": 1, "statements": named });
        }));
        assert!(read.is_ok(), "{list}");
    }
    for list in disordered {
        assert_eq!(
            refused_at(names(list.clone())),
            Some("imports.external.packages"),
            "{list}"
        );
    }
}
