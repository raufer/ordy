// SPDX-License-Identifier: MIT OR Apache-2.0
//! The path judged for a root dropped, as it is written and as a reader reads it and refuses it (9.3 and 2.8 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use super::example::{drop_at_the_top, example, meets, planted, refused_in};
use crate::{Bounded, DroppedRoot, Profile, Project};

/// Returns the example's profile as a value, with `roots` as its roots dropped, each written out, in `roots.dropped` and under the top's project, whose file states each.
fn dropping(roots: &Value) -> Value {
    planted(|profile| drop_at_the_top(profile, roots))
}

/// A root dropped is written with the path judged for it where it has one, and without the field where it has none, and reads back as it was written.
///
/// Scenario: the example's profile is given two roots dropped, each stated by `pyproject.toml`, in `roots.dropped` and under that file's project: `data`, with `data/assets` as the path judged for it, and `plugins`, with none. It is written as its value, held to the committed schema, and read.
///
/// Expected behavior:
/// - the first is written with `judged`, `data/assets`, and the second with its `folder` and its `file` alone;
/// - the value meets the committed schema;
/// - the value is read as the profile that was written.
#[test]
fn a_root_dropped_is_written_with_the_path_judged_for_it_where_it_has_one() {
    let root = |folder: &str, judged: Option<&str>| DroppedRoot {
        folder: folder.to_owned(),
        file: "pyproject.toml".to_owned(),
        judged: judged.map(str::to_owned),
    };
    let dropped = vec![root("data", Some("data/assets")), root("plugins", None)];
    let mut profile = example();
    let [top, tools] = profile.roots.by_project.items() else {
        panic!("the example lists two projects");
    };
    profile.roots.by_project = Bounded::of(vec![
        Project {
            dropped: Bounded::of(dropped.clone()),
            ..top.clone()
        },
        tools.clone(),
    ]);
    profile.roots.dropped = Bounded::of(dropped);

    let value = profile.value();

    assert_eq!(
        value["roots"]["dropped"]["roots"],
        json!([
            { "folder": "data", "file": "pyproject.toml", "judged": "data/assets" },
            { "folder": "plugins", "file": "pyproject.toml" }
        ])
    );
    assert!(meets(&value), "{value}");
    assert_eq!(Profile::read(&value), Ok(profile));
}

/// A reader refuses a root dropped whose path judged is no text, is empty or is the root's own folder, and the committed schema refuses the first two.
///
/// Scenario: the example's profile is read with its one root dropped, `plugins` of `pyproject.toml`, given a `judged` one way at a time: the number 3; the empty text; `plugins`, its own folder; and `plugins/extra`, a path under it.
///
/// Expected behavior:
/// - each of the first three is refused at `roots.dropped`;
/// - the first two do not meet the committed schema, and the third meets it: a schema does not compare two fields;
/// - the fourth is read, with `plugins/extra` as the path judged.
#[test]
fn a_reader_refuses_a_path_judged_that_is_no_text_is_empty_or_is_the_root_itself() {
    let with = |judged: Value| {
        dropping(&json!([{ "folder": "plugins", "file": "pyproject.toml", "judged": judged }]))
    };
    let (number, empty, itself) = (with(json!(3)), with(json!("")), with(json!("plugins")));
    let under = with(json!("plugins/extra"));

    let refused = [&number, &empty, &itself].map(refused_in);
    let read = Profile::read(&under).map(|profile| {
        let judged = |root: &DroppedRoot| root.judged.clone();
        profile
            .roots
            .dropped
            .items()
            .iter()
            .map(judged)
            .collect::<Vec<_>>()
    });

    assert_eq!(refused, [Some("roots.dropped"); 3]);
    assert_eq!([&number, &empty, &itself].map(meets), [false, false, true]);
    assert_eq!(read, Ok(vec![Some("plugins/extra".to_owned())]));
}

/// A reader refuses a root dropped whose path judged is no path under the root's folder, which the committed schema cannot refuse.
///
/// Scenario: the example's profile is read with its one root dropped, of `pyproject.toml`, given a folder and a `judged` one pair at a time: under the folder `svc/api`, the paths `svc`, `svc/apiary/core`, `web/core`, `svc/api/../core`, `svc/api/` and `svc/api/core/handlers`; and under the folder `.`, the paths `../core`, `./core` and `core`.
///
/// Expected behavior:
/// - under `svc/api`, the folder above it, a path under a folder whose name begins with its own, a path under another folder, a path that climbs and a path that ends in `/` are each refused at `roots.dropped`, and each meets the committed schema;
/// - under `.`, `../core` and `./core` are refused at `roots.dropped`;
/// - `svc/api/core/handlers` under `svc/api` and `core` under `.` are read, each with its path judged.
#[test]
fn a_reader_refuses_a_path_judged_that_is_no_path_under_the_root_s_folder() {
    let with = |folder: &str, judged: &str| {
        dropping(&json!([{ "folder": folder, "file": "pyproject.toml", "judged": judged }]))
    };
    let outside = [
        "svc",
        "svc/apiary/core",
        "web/core",
        "svc/api/../core",
        "svc/api/",
    ]
    .map(|judged| with("svc/api", judged));
    let above_the_top = ["../core", "./core"].map(|judged| with(".", judged));
    let judged = |value: &Value| {
        Profile::read(value).map(|profile| {
            let judged = |root: &DroppedRoot| root.judged.clone();
            profile
                .roots
                .dropped
                .items()
                .iter()
                .map(judged)
                .collect::<Vec<_>>()
        })
    };

    let refused = outside.each_ref().map(refused_in);
    let refused_at_the_top = above_the_top.each_ref().map(refused_in);
    let deep = judged(&with("svc/api", "svc/api/core/handlers"));
    let top = judged(&with(".", "core"));

    assert_eq!(refused, [Some("roots.dropped"); 5]);
    assert_eq!(outside.each_ref().map(meets), [true; 5]);
    assert_eq!(refused_at_the_top, [Some("roots.dropped"); 2]);
    assert_eq!(deep, Ok(vec![Some("svc/api/core/handlers".to_owned())]));
    assert_eq!(top, Ok(vec![Some("core".to_owned())]));
}
