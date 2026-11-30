// SPDX-License-Identifier: MIT OR Apache-2.0
//! What stands at paths through links: how many of the graph's files do, a `pyproject.toml` that founds no project there, and the names that several files bear, as they are written, read back and refused (3.6, 9.10, 10.10, 2.12 and 2.15 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use crate::profile::tests::example::{example, meets, planted, refused_at, whole};
use crate::profile::tests::flat::{ADDS, HELD_PASSED};
use crate::profile::tests::projects::{GIVES, LIST, ORDER, PASSED, inferred, projects, said};
use crate::{Bounded, PassedOver, Profile, Project, Why};

/// Returns the entry of the list by project for a `pyproject.toml` at the path `file`, through a link, whose bytes are those of the file that the tree lists at `listed_at`: no root of its own and none dropped.
fn linked(file: &str, listed_at: &str) -> Value {
    json!({
        "file": file,
        "used": whole("roots", &json!([])),
        "dropped": whole("roots", &json!([])),
        "why": "link",
        "listed_at": listed_at
    })
}

/// Gives `profile`, the example's, a `pyproject.toml` at `vendor/pyproject.toml`, through a link, listed at `tools/pyproject.toml`: third in the list by project, and second among what was passed over.
fn through_a_link(profile: &mut Value) {
    let entry = linked("vendor/pyproject.toml", "tools/pyproject.toml");
    projects(profile).as_array_mut().unwrap().push(entry);
    profile["roots"]["by_project"]["count"] = json!(3);
    profile["roots"]["by_project"]["total"] = json!(3);
    let passed = json!({ "file": "vendor/pyproject.toml", "why": "link", "listed_at": "tools/pyproject.toml" });
    let flat = &mut profile["roots"]["passed_over"];
    flat["projects"].as_array_mut().unwrap().push(passed);
    flat["count"] = json!(2);
    flat["total"] = json!(2);
}

/// A `pyproject.toml` at a path through a link is written in the list by project with no root, the why `link` and the path at which the tree lists the file, and among what was passed over, and reads back.
///
/// Scenario: the example's profile is given, after its two projects, the entry of `vendor/pyproject.toml`, passed over for `link` and listed at `tools/pyproject.toml`, in the list by project and in `roots.passed_over`. It is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - the third entry of the list by project is exactly the value below: its `file`, `used` and `dropped` naming nothing, `why` and `listed_at`, with no `detail`;
/// - the second entry of `roots.passed_over` is its `file`, `why` and `listed_at`;
/// - the value meets the committed schema, and reads back as the profile that was written.
#[test]
fn a_pyproject_toml_at_a_path_through_a_link_is_written_with_where_the_tree_lists_it() {
    let why = Why::Link {
        listed_at: "tools/pyproject.toml".to_owned(),
    };
    let mut profile = example();
    let mut listed = profile.roots.by_project.items().to_vec();
    listed.push(Project {
        file: Some("vendor/pyproject.toml".to_owned()),
        used: Bounded::of(Vec::new()),
        dropped: Bounded::of(Vec::new()),
        why: Some(why.clone()),
    });
    profile.roots.by_project = Bounded::of(listed);
    let mut passed = profile.roots.passed_over.items().to_vec();
    passed.push(PassedOver {
        file: "vendor/pyproject.toml".to_owned(),
        why,
    });
    profile.roots.passed_over = Bounded::of(passed);

    let value = profile.value();

    assert_eq!(
        value["roots"]["by_project"]["projects"][2].to_string(),
        r#"{"file":"vendor/pyproject.toml","used":{"count":0,"total":0,"truncated":false,"roots":[]},"dropped":{"count":0,"total":0,"truncated":false,"roots":[]},"why":"link","listed_at":"tools/pyproject.toml"}"#
    );
    assert_eq!(
        value["roots"]["passed_over"]["projects"][1].to_string(),
        r#"{"file":"vendor/pyproject.toml","why":"link","listed_at":"tools/pyproject.toml"}"#
    );
    assert!(meets(&value));
    assert_eq!(value, planted(through_a_link));
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// A reader refuses a `pyproject.toml` at a path through a link that does not hold together: one with a root, with a `detail`, with no `listed_at`, listed at its own path, or carried by one of the two lists alone or otherwise; and a `listed_at` beside another why or beside none.
///
/// Scenario: the example's profile with the entry of `vendor/pyproject.toml`, passed over for `link` and listed at `tools/pyproject.toml`, is read with one thing changed at a time: the entry given the inferred root `vendor`; given a `detail`; without its `listed_at`; listed at `vendor/pyproject.toml`; the project of `tools`, passed over for `form`, given a `listed_at`; the top's project, not passed over, given a `listed_at`; the entry taken out of `roots.passed_over` alone; and the entry of `roots.passed_over` listed at `lib/pyproject.toml`. The second and the third, and the entry of `roots.passed_over` without its `listed_at`, are held to the committed schema.
///
/// Expected behavior:
/// - the entry with a root is refused at `roots.by_project`, for a root where the why is `link`;
/// - the entry with a `detail`, the one with no `listed_at`, and the `listed_at` beside `form` and beside no why are refused there as not written as the page writes a project;
/// - the entry listed at its own path is refused there, for what a project passed over carries;
/// - the entry that `roots.passed_over` lacks is refused there for the totals, and the one that it lists elsewhere for what the project of its file carries;
/// - the committed schema refuses the three.
#[test]
fn a_reader_refuses_a_pyproject_toml_at_a_path_through_a_link_that_does_not_hold_together() {
    let changed = |change: fn(&mut Value)| {
        move |profile: &mut Value| {
            through_a_link(profile);
            change(profile);
        }
    };
    let rooted = said(changed(|profile| {
        projects(profile)[2]["used"] = whole("roots", &json!([inferred("vendor")]));
    }));
    let detailed: fn(&mut Value) = |profile| projects(profile)[2]["detail"] = json!("words");
    let unlisted: fn(&mut Value) = |profile| {
        projects(profile)[2]
            .as_object_mut()
            .unwrap()
            .remove("listed_at");
    };
    let form = said(changed(|profile| {
        projects(profile)[1]["listed_at"] = json!("lib/pyproject.toml");
    }));
    let plain = said(changed(|profile| {
        projects(profile)[0]["listed_at"] = json!("lib/pyproject.toml");
    }));
    let own = said(changed(|profile| {
        projects(profile)[2]["listed_at"] = json!("vendor/pyproject.toml");
    }));
    let lacked = said(changed(|profile| {
        let flat = &mut profile["roots"]["passed_over"];
        flat["projects"].as_array_mut().unwrap().pop();
        flat["count"] = json!(1);
        flat["total"] = json!(1);
    }));
    let elsewhere = said(changed(|profile| {
        profile["roots"]["passed_over"]["projects"][1]["listed_at"] = json!("lib/pyproject.toml");
    }));
    let flat_unlisted: fn(&mut Value) = |profile| {
        let passed = &mut profile["roots"]["passed_over"]["projects"][1];
        passed.as_object_mut().unwrap().remove("listed_at");
    };

    assert_eq!(rooted, Some(GIVES));
    assert_eq!(said(changed(detailed)), Some(LIST));
    assert_eq!(said(changed(unlisted)), Some(LIST));
    assert_eq!([form, plain], [Some(LIST); 2]);
    assert_eq!(own, Some(PASSED));
    assert_eq!(lacked, Some(ADDS));
    assert_eq!(elsewhere, Some(HELD_PASSED));
    for unwritten in [detailed, unlisted, flat_unlisted] {
        assert!(!meets(&planted(changed(unwritten))));
    }
}

/// A `pyproject.toml` at a path through a link at the top stands directly after the top that holds no file, and is refused after a top that holds one, or before the top.
///
/// Scenario: the example's profile is read with a top that holds no `pyproject.toml`, rooted at the top, inferred, and the link's entry `pyproject.toml`, listed at `conf/pyproject.toml`, in the list by project and in `roots.passed_over`: the entry second, after the top; then first, before it; and then second after the example's own top, whose file is `pyproject.toml`.
///
/// Expected behavior:
/// - after the top that holds no file, the entry is read, the files of the three entries being none, `pyproject.toml` and `tools/pyproject.toml`;
/// - before the top, and after a top whose file is `pyproject.toml`, it is refused at `roots.by_project`, for the order of the projects.
#[test]
fn a_pyproject_toml_through_a_link_at_the_top_stands_after_the_top_that_holds_no_file() {
    let entry = || linked("pyproject.toml", "conf/pyproject.toml");
    let flat = |profile: &mut Value| {
        let passed = json!([
            { "file": "pyproject.toml", "why": "link", "listed_at": "conf/pyproject.toml" },
            profile["roots"]["passed_over"]["projects"][0].clone()
        ]);
        profile["roots"]["passed_over"] = whole("projects", &passed);
    };
    let bare = move |at: usize| {
        move |profile: &mut Value| {
            let roots = json!([inferred("."), inferred("tools")]);
            profile["roots"]["used"] = whole("roots", &roots);
            profile["roots"]["dropped"] = whole("roots", &json!([]));
            let top = json!({
                "used": whole("roots", &json!([inferred(".")])),
                "dropped": whole("roots", &json!([]))
            });
            let tools = projects(profile)[1].clone();
            let mut listed = vec![top, tools];
            listed.insert(at, entry());
            profile["roots"]["by_project"] = whole("projects", &json!(listed));
            flat(profile);
        }
    };
    let filed = move |profile: &mut Value| {
        projects(profile).as_array_mut().unwrap().insert(1, entry());
        profile["roots"]["by_project"]["count"] = json!(3);
        profile["roots"]["by_project"]["total"] = json!(3);
        flat(profile);
    };

    let read = Profile::read(&planted(bare(1))).map(|profile| {
        let listed = profile.roots.by_project.items().iter();
        listed
            .map(|project| project.file.clone())
            .collect::<Vec<_>>()
    });

    assert_eq!(
        read,
        Ok(vec![
            None,
            Some("pyproject.toml".to_owned()),
            Some("tools/pyproject.toml".to_owned())
        ])
    );
    assert_eq!(said(bare(0)), Some(ORDER));
    assert_eq!(said(filed), Some(ORDER));
}

/// A reader holds the files at paths through links to the graph's files, and the names that several files bear to half of them, and refuses a profile that lacks either count.
///
/// Scenario: the example's profile, of 6 source files and 1 test file, is read with `files.through_links` absent, written `2.0`, 8 and 7; and with `imports.several` absent, its `names` absent, and its `names` 4 and 3. The profiles that lack a count are held to the committed schema.
///
/// Expected behavior:
/// - `files.through_links` absent, and written with a fraction, is refused at `files.through_links`; 8, more than the 7 files, is refused there, and 7 is read;
/// - `imports.several` absent is refused at `imports.several`, and its `names` absent at `imports.several.names`; 4 names, which eight files at least would bear, are refused there, and 3 are read;
/// - the committed schema refuses each of the three profiles that lack a count.
#[test]
fn a_reader_holds_the_files_through_links_and_the_names_of_several_files_to_the_files() {
    let through =
        |count: Value| move |profile: &mut Value| profile["files"]["through_links"] = count;
    let names =
        |count: Value| move |profile: &mut Value| profile["imports"]["several"]["names"] = count;
    let without = |part: &'static str, key: &'static str| {
        move |profile: &mut Value| {
            profile[part].as_object_mut().unwrap().remove(key);
        }
    };
    let unnamed = |profile: &mut Value| {
        profile["imports"]["several"]
            .as_object_mut()
            .unwrap()
            .remove("names");
    };

    assert_eq!(
        refused_at(without("files", "through_links")),
        Some("files.through_links")
    );
    assert_eq!(refused_at(through(json!(2.0))), Some("files.through_links"));
    assert_eq!(refused_at(through(json!(8))), Some("files.through_links"));
    let read =
        Profile::read(&planted(through(json!(7)))).map(|profile| profile.files.through_links);
    assert_eq!(read, Ok(7));
    assert_eq!(
        refused_at(without("imports", "several")),
        Some("imports.several")
    );
    assert_eq!(refused_at(unnamed), Some("imports.several.names"));
    assert_eq!(refused_at(names(json!(4))), Some("imports.several.names"));
    let read =
        Profile::read(&planted(names(json!(3)))).map(|profile| profile.imports.several.names);
    assert_eq!(read, Ok(3));
    assert!(!meets(&planted(without("files", "through_links"))));
    assert!(!meets(&planted(without("imports", "several"))));
    assert!(!meets(&planted(unnamed)));
}
