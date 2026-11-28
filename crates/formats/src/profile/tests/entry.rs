// SPDX-License-Identifier: MIT OR Apache-2.0
//! One project of the list by project, as a reader reads it and refuses it: its `file`, its two lists as lists and their items, a project inside another's folder, and what a project with no `file` may hold (2.9 of `docs/spec/profile.md`).

use serde_json::{Value, json};

use super::example::{Plant, planted, whole};
use super::projects::{DROPS, GIVES, LIST, ORDER, inferred, project, projects, said, stated};
use crate::Profile;

/// A reader reads a project that stands inside another's folder after it, as the order of their folders puts them, and refuses the two in the order of their files' paths.
///
/// Scenario: the example's profile is given a third project, of `tools/deep/pyproject.toml`, with its inferred root `tools/deep`, a root of the codebase after `tools`. It is read with that project after `tools`', whose folder holds its own, and with the two the other way about, as the paths `tools/deep/pyproject.toml` and `tools/pyproject.toml` would stand.
///
/// Expected behavior:
/// - the first is read, its projects those of `pyproject.toml`, `tools/pyproject.toml` and `tools/deep/pyproject.toml`, in that order;
/// - the second is refused at `roots.by_project`, for the order of its projects.
#[test]
fn a_reader_reads_a_project_inside_another_s_folder_after_it_and_refuses_the_files_order() {
    let nested = |inner_first: bool| {
        move |profile: &mut Value| {
            let roots = json!([
                stated("src", "pyproject.toml"),
                inferred("tools"),
                inferred("tools/deep")
            ]);
            profile["roots"]["used"] = whole("roots", &roots);
            let deep = project(
                "tools/deep/pyproject.toml",
                &json!([inferred("tools/deep")]),
                &json!([]),
            );
            let mut named = projects(profile).as_array().cloned().unwrap_or_default();
            named.insert(if inner_first { 1 } else { 2 }, deep);
            profile["roots"]["by_project"] = whole("projects", &json!(named));
        }
    };

    let by_folder = Profile::read(&planted(nested(false))).map(|profile| {
        let files = profile.roots.by_project.items().iter();
        files
            .map(|project| project.file.clone().unwrap_or_default())
            .collect::<Vec<_>>()
    });
    let by_file = said(nested(true));

    assert_eq!(
        by_folder,
        Ok(vec![
            "pyproject.toml".to_owned(),
            "tools/pyproject.toml".to_owned(),
            "tools/deep/pyproject.toml".to_owned()
        ])
    );
    assert_eq!(by_file, Some(ORDER));
}

/// A reader refuses a project whose `file` is present and is an empty text or no text.
///
/// Scenario: the example's profile is read with the `file` of its second project, that of `tools/pyproject.toml`, changed one way at a time: to the empty text, and to the number 7.
///
/// Expected behavior:
/// - each of the two is refused at `roots.by_project`, as a project that is not written as the page writes one.
#[test]
fn a_reader_refuses_a_project_whose_file_is_empty_or_no_text() {
    let files = [json!(""), json!(7)];

    let refused = files.map(|file| said(move |profile| projects(profile)[1]["file"] = file));

    assert_eq!(refused, [Some(LIST); 2]);
}

/// A reader refuses a project one of whose two lists is not written as a list is, or holds an item that is no root and no root dropped as the flat lists read one.
///
/// Scenario: the example's profile is read with its top's project, which has `src`, stated, and drops `plugins`, changed one way at a time, the flat lists as they were: its `used` counting 2 where it names 1; its root given the source `guessed`; its root `inferred` and still carrying its `file`; its `dropped` said to be truncated where it names every root; its root dropped without its `folder`; and its root dropped given a path judged that is no text, that is empty, that is the root's own folder, and that stands outside the root, `elsewhere/kit`.
///
/// Expected behavior:
/// - each of the nine is refused at `roots.by_project`, as a project that is not written as the page writes one.
#[test]
fn a_reader_refuses_a_project_whose_lists_or_their_items_are_not_written_as_the_page_writes_them() {
    let lists: [Plant; 5] = [
        |top| top["used"]["count"] = json!(2),
        |top| top["used"]["roots"][0]["source"] = json!("guessed"),
        |top| top["used"]["roots"][0]["source"] = json!("inferred"),
        |top| top["dropped"]["truncated"] = json!(true),
        |top| {
            top["dropped"]["roots"][0]
                .as_object_mut()
                .unwrap()
                .remove("folder");
        },
    ];
    let paths = [
        json!(3),
        json!(""),
        json!("plugins"),
        json!("elsewhere/kit"),
    ];

    let listed = lists.map(|plant| said(move |profile| plant(&mut projects(profile)[0])));
    let judged = paths.map(|path| {
        said(move |profile| projects(profile)[0]["dropped"]["roots"][0]["judged"] = path)
    });

    assert_eq!(listed, [Some(LIST); 5]);
    assert_eq!(judged, [Some(LIST); 4]);
}

/// A reader refuses a project that carries `why` with a `detail` that is an empty text or no text.
///
/// Scenario: the example's profile is read with the `detail` of its second project, passed over for `form`, changed one way at a time, `roots.passed_over` as it was: to the empty text, and to the number 5.
///
/// Expected behavior:
/// - each of the two is refused at `roots.by_project`, as a project that is not written as the page writes one.
#[test]
fn a_reader_refuses_a_project_passed_over_whose_detail_is_empty_or_no_text() {
    let details = [json!(""), json!(5)];

    let refused =
        details.map(|detail| said(move |profile| projects(profile)[1]["detail"] = detail));

    assert_eq!(refused, [Some(LIST); 2]);
}

/// A reader refuses a root `given` among a project's roots where it stands beside a root that is not, as it refuses one alone.
///
/// Scenario: the example's profile is read with its top's project given a second root after `src`, stated: `lib`, whose source is `given`.
///
/// Expected behavior:
/// - it is refused at `roots.by_project`, for the roots that a project has.
#[test]
fn a_reader_refuses_a_root_given_beside_a_stated_root_of_a_project() {
    let beside = said(|profile| {
        let two = json!([
            stated("src", "pyproject.toml"),
            { "folder": "lib", "source": "given" }
        ]);
        projects(profile)[0]["used"] = whole("roots", &two);
    });

    assert_eq!(beside, Some(GIVES));
}

/// A reader refuses a project with no `file` that drops a root, whichever file that root names.
///
/// Scenario: the example's profile is read with the top, inferred, in the place of `src` among its roots, and its top's project with no `file`, the top as its one inferred root, and one root dropped: `plugins`, stated by `pyproject.toml`, as `roots.dropped` still holds it.
///
/// Expected behavior:
/// - it is refused at `roots.by_project`, for the roots that a project drops.
#[test]
fn a_reader_refuses_a_project_with_no_file_that_drops_a_root() {
    let fileless = said(|profile| {
        let roots = json!([inferred("."), inferred("tools")]);
        profile["roots"]["used"] = whole("roots", &roots);
        let plugins = json!([{ "folder": "plugins", "file": "pyproject.toml" }]);
        projects(profile)[0] = json!({
            "used": whole("roots", &json!([inferred(".")])),
            "dropped": whole("roots", &plugins)
        });
    });

    assert_eq!(fileless, Some(DROPS));
}
