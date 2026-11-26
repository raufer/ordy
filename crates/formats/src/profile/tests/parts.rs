// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots, the imports and the cycles that only possible edges close, as a reader reads them and refuses what does not hold together.

use serde_json::{Value, json};

use super::example::{Plant, example, planted, refused_at};
use crate::{Listed, Possible, Profile};

/// A profile with the roots, the imports and the cycles that only possible edges close reads back as it was written.
///
/// Scenario: the example's profile, with one cycle of three files, `w.py`, `x.py` and `y.py`, that only possible edges close, is written as its value and read.
///
/// Expected behavior:
/// - the value is read as the profile, its roots, its imports and its cycles of both kinds as they were.
#[test]
fn a_profile_with_its_roots_imports_and_possible_cycles_reads_back() {
    let mut profile = example();
    profile.cycles.possible = Possible {
        count: 1,
        largest: Some(Listed::of(&[
            "w.py".to_owned(),
            "x.py".to_owned(),
            "y.py".to_owned(),
        ])),
    };

    assert_eq!(Profile::read(&profile.value()), Ok(profile));
}

/// Returns the plant that puts `value` at the root at `at` of `roots.used`.
fn root_at(profile: &mut Value, at: usize, value: Value) {
    profile["roots"]["used"]["roots"][at] = value;
}

/// A reader refuses roots and projects passed over that do not hold together.
///
/// Scenario: the example's profile is read with one thing changed at a time: the second root named as the first; a root stated with no file; a root given with a file; a root of another source; the projects passed over out of the order of their files' paths; a project passed over as invalid with no detail; one passed over for a root that holds no file with no root; one passed over for another reason; and a list of roots that says it names 3 and names 2.
///
/// Expected behavior:
/// - each of the first four, and the last, is refused at `roots.used`;
/// - the other four are each refused at `roots.passed_over`.
#[test]
fn a_reader_refuses_roots_and_projects_passed_over_that_do_not_hold_together() {
    let two = |second: Value| {
        move |profile: &mut Value| {
            profile["roots"]["passed_over"] = json!({
                "count": 2, "total": 2, "truncated": false,
                "projects": [{ "file": "z/pyproject.toml", "why": "form" }, second]
            });
        }
    };
    let used: [Plant; 4] = [
        |profile| root_at(profile, 1, json!({ "folder": "src", "source": "inferred" })),
        |profile| root_at(profile, 0, json!({ "folder": "src", "source": "stated" })),
        |profile| {
            root_at(
                profile,
                1,
                json!({ "folder": "tools", "source": "given", "file": "pyproject.toml" }),
            );
        },
        |profile| {
            root_at(
                profile,
                1,
                json!({ "folder": "tools", "source": "guessed" }),
            );
        },
    ];

    for plant in used {
        assert_eq!(refused_at(plant), Some("roots.used"));
    }
    assert_eq!(
        refused_at(|profile| profile["roots"]["used"]["count"] = json!(3)),
        Some("roots.used")
    );
    assert_eq!(
        refused_at(two(json!({ "file": "a/pyproject.toml", "why": "form" }))),
        Some("roots.passed_over")
    );
    for project in [
        json!({ "file": "zz/pyproject.toml", "why": "invalid" }),
        json!({ "file": "zz/pyproject.toml", "why": "empty_root" }),
        json!({ "file": "zz/pyproject.toml", "why": "lost" }),
    ] {
        assert_eq!(refused_at(two(project)), Some("roots.passed_over"));
    }
}

/// A reader refuses external packages that are out of their order or entered by more statements than enter any.
///
/// Scenario: the example's profile, whose 5 statements enter `requests` by 3 and `yaml` by 2, is read with one thing changed at a time: the two packages in the other order; `yaml` entered by 3, as many as `requests`, after it; `yaml` entered by 0; `requests` entered by 6, more than the 5 statements; and `imports.missing.names` missing.
///
/// Expected behavior:
/// - the first four are refused at `imports.external.packages`; the order of two packages of as many statements is that of their names, so `requests` and then `yaml`, each entered by 3, is read;
/// - the last is refused at `imports.missing.names`.
#[test]
fn a_reader_refuses_external_packages_out_of_their_order_or_over_the_statements() {
    let names = |names: Value| {
        move |profile: &mut Value| {
            profile["imports"]["external"]["packages"]["names"] = names.clone();
        }
    };
    let package = |name: &str, statements: u64| json!({ "name": name, "statements": statements });

    let swapped = names(json!([package("yaml", 2), package("requests", 3)]));
    let tied = names(json!([package("requests", 3), package("yaml", 3)]));
    let tied_back = names(json!([package("yaml", 3), package("requests", 3)]));
    let none = names(json!([package("requests", 3), package("yaml", 0)]));
    let over = names(json!([package("requests", 6), package("yaml", 2)]));

    assert_eq!(refused_at(swapped), Some("imports.external.packages"));
    assert_eq!(refused_at(tied_back), Some("imports.external.packages"));
    assert_eq!(refused_at(none), Some("imports.external.packages"));
    assert_eq!(refused_at(over), Some("imports.external.packages"));
    assert!(Profile::read(&planted(tied)).is_ok());
    assert_eq!(
        refused_at(|profile| {
            profile["imports"]["missing"]
                .as_object_mut()
                .map(|missing| missing.remove("names"));
        }),
        Some("imports.missing.names")
    );
}

/// A reader holds the cycles that only possible edges close to their count and to the source files, as it holds the certain ones.
///
/// Scenario: the example's profile, of 6 source files, is read with its possible cycles changed one way at a time: a count of 1 with no largest; a count of 0 with a largest; a largest of one file; and two cycles whose largest holds 6 files, which with two files for the other do not fit.
///
/// Expected behavior:
/// - the first three are refused at `cycles.possible.largest`;
/// - the last is refused at `cycles.possible`.
#[test]
fn a_reader_holds_the_possible_cycles_to_their_count_and_the_source_files() {
    let possible =
        |cycles: Value| move |profile: &mut Value| profile["cycles"]["possible"] = cycles.clone();
    let largest = |files: &[&str]| json!({ "count": files.len(), "total": files.len(), "truncated": false, "files": files });

    let missing = possible(json!({ "count": 1 }));
    let extra = possible(json!({ "count": 0, "largest": largest(&["w.py", "x.py"]) }));
    let alone = possible(json!({ "count": 1, "largest": largest(&["w.py"]) }));
    let unfit = possible(json!({
        "count": 2,
        "largest": largest(&["a.py", "b.py", "c.py", "d.py", "e.py", "f.py"])
    }));

    for plant in [missing, extra, alone] {
        assert_eq!(refused_at(plant), Some("cycles.possible.largest"));
    }
    assert_eq!(refused_at(unfit), Some("cycles.possible"));
}

/// A reader refuses roots dropped that do not hold together, and reads two of one file in the order stated.
///
/// Scenario: the example's profile, which drops `plugins` of `pyproject.toml`, is read with its roots dropped changed one way at a time: a root with no file; a root whose folder is empty; two roots whose files' paths are out of their order, `z/pyproject.toml` before `a/pyproject.toml`; a list that says it names 2 and names 1; and two roots of `pyproject.toml`, `z` and then `a`, in the order stated.
///
/// Expected behavior:
/// - each of the first four is refused at `roots.dropped`;
/// - the last is read, its two roots in the order written.
#[test]
fn a_reader_refuses_roots_dropped_that_do_not_hold_together() {
    let dropped = |roots: Value| {
        move |profile: &mut Value| {
            let count = roots.as_array().map_or(0, Vec::len);
            profile["roots"]["dropped"] =
                json!({ "count": count, "total": count, "truncated": false, "roots": roots });
        }
    };
    let pair = |first: &str, second: &str| json!([{ "folder": "x", "file": first }, { "folder": "y", "file": second }]);

    let refused = [
        refused_at(dropped(json!([{ "folder": "plugins" }]))),
        refused_at(dropped(json!([{ "folder": "", "file": "pyproject.toml" }]))),
        refused_at(dropped(pair("z/pyproject.toml", "a/pyproject.toml"))),
        refused_at(|profile| profile["roots"]["dropped"]["count"] = json!(2)),
    ];
    let kept = planted(dropped(json!([
        { "folder": "z", "file": "pyproject.toml" },
        { "folder": "a", "file": "pyproject.toml" }
    ])));
    let read = Profile::read(&kept).map(|profile| {
        profile
            .roots
            .dropped
            .items()
            .iter()
            .map(|root| root.folder.clone())
            .collect::<Vec<_>>()
    });

    assert_eq!(refused, [Some("roots.dropped"); 4]);
    assert_eq!(read, Ok(vec!["z".to_owned(), "a".to_owned()]));
}
