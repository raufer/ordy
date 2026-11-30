// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reader of a profile across its lists: lists that cannot all be lists of the graph's files, each path that a list lacks counted beside what it counts, and what was left out and the projects passed over, which are no files of the graph.

use serde_json::json;

use super::example::{DETAIL, planted, refused_in, whole};
use crate::Profile;

/// Returns the paths `<stem>000.py` to `<stem>099.py`, the first 100 of a list, in order.
fn hundred(stem: &str) -> Vec<String> {
    (0..100)
        .map(|number| format!("{stem}{number:03}.py"))
        .collect()
}

/// A reader refuses lists that cannot all be lists of the graph's files, a truncated list lacking each path that it does not name before its last.
///
/// Scenario: a profile of 101 source files, no test file and no cycle, whose files not admitted count 101 and name the first 100, `p000.py` to `p099.py`, is read with one capped file at a time: `a.py`, before them; `p098a.py`, between two of them; `p050.py`, one of them; and `q.py`, after them. Then a profile of 101 source files whose one cycle counts 101 and names `c000.py` to `c099.py` is read with one file not admitted, `a.py`.
///
/// Expected behavior:
/// - the profiles whose capped file is `a.py` or `p098a.py`, which the files not admitted lack, 102 files in all, are refused at `files`;
/// - the profiles whose capped file is `p050.py` or `q.py` are read;
/// - the profile whose largest cycle lacks the file not admitted is refused at `files`.
#[test]
fn a_reader_refuses_lists_that_cannot_all_be_lists_of_the_graphs_files() {
    let first = |stem: &str| json!({ "count": 100, "total": 101, "truncated": true, "files": hundred(stem) });
    let one = |path: &str| json!({ "count": 1, "total": 1, "truncated": false, "files": [path] });
    let capped = |path: &str| {
        planted(|profile| {
            profile["files"] = json!({ "source": 101, "test": 0, "through_links": 0 });
            profile["cycles"] =
                json!({ "when": "at-import", "count": 0, "possible": { "count": 0 } });
            profile["unread"]["not_admitted"] = first("p");
            profile["unread"]["capped"] = one(path);
        })
    };
    let cycle = planted(|profile| {
        profile["files"] = json!({ "source": 101, "test": 0, "through_links": 0 });
        profile["cycles"] = json!({ "when": "at-import", "count": 1, "largest": first("c"), "possible": { "count": 0 } });
        profile["unread"]["not_admitted"] = one("a.py");
    });

    assert_eq!(refused_in(&capped("a.py")), Some("files"));
    assert_eq!(refused_in(&capped("p098a.py")), Some("files"));
    assert!(Profile::read(&capped("p050.py")).is_ok());
    assert!(Profile::read(&capped("q.py")).is_ok());
    assert_eq!(refused_in(&cycle), Some("files"));
}

/// A reader holds no list of what was left out to the graph's files, and reads back a path that is no text in its written form.
///
/// Scenario: the example's profile, of 7 files, is read with 150 links left out, the first 100 named, `l000.py` to `l099.py`, each as leading to nothing; and with one file whose path is no text, written `odd\xff.py`, its byte `0xff` as `\xff`.
///
/// Expected behavior:
/// - the profile of 150 links among 7 files is read, its links counting 150;
/// - the profile whose file has no text for a path is read, and written again to the same line.
#[test]
fn a_reader_holds_no_list_of_what_was_left_out_to_the_files() {
    let links = planted(|profile| {
        let links: Vec<serde_json::Value> = hundred("l")
            .iter()
            .map(|path| json!({ "path": path, "why": "nothing" }))
            .collect();
        profile["unread"]["left_out"]["links"] =
            json!({ "count": 100, "total": 150, "truncated": true, "links": links });
    });
    let odd = planted(|profile| {
        profile["unread"]["left_out"]["not_text"] =
            json!({ "count": 1, "total": 1, "truncated": false, "files": ["odd\\xff.py"] });
    });

    let read = Profile::read(&links).map(|profile| profile.unread.left_out.links.total());
    assert_eq!(read, Ok(150));
    let again = Profile::read(&odd).map(|profile| profile.value());
    assert_eq!(again, Ok(odd));
}

/// A reader holds no list of the projects passed over to the graph's files.
///
/// Scenario: the example's profile, of 7 files, is read with 150 projects passed over for a form that is not read, the first 100 named, `s000/pyproject.toml` to `s099/pyproject.toml`, with a list by project of 152 that names the top's project and the first 99 of them, each with its inferred root, and with a `roots.used` of 152 that names the first 100 roots of those projects.
///
/// Expected behavior:
/// - the profile is read, its list counting 150.
#[test]
fn a_reader_holds_no_list_of_projects_passed_over_to_the_files() {
    let projects: Vec<serde_json::Value> = (0..100)
        .map(|at| json!({ "file": format!("s{at:03}/pyproject.toml"), "why": "form", "detail": DETAIL }))
        .collect();
    let passed = planted(|profile| {
        let top = profile["roots"]["by_project"]["projects"][0].clone();
        let listed = projects.iter().take(99).map(|passed| {
            let folder = passed["file"]
                .as_str()
                .unwrap()
                .trim_end_matches("/pyproject.toml");
            let inferred = json!([{ "folder": folder, "source": "inferred" }]);
            json!({
                "file": passed["file"],
                "used": whole("roots", &inferred),
                "dropped": whole("roots", &json!([])),
                "why": "form",
                "detail": DETAIL
            })
        });
        let by_project: Vec<serde_json::Value> = std::iter::once(top).chain(listed).collect();
        profile["roots"]["by_project"] =
            json!({ "count": 100, "total": 152, "truncated": true, "projects": by_project });
        profile["roots"]["passed_over"] =
            json!({ "count": 100, "total": 150, "truncated": true, "projects": projects });
        let mut used = vec![profile["roots"]["used"]["roots"][0].clone()];
        used.extend(
            (0..99).map(|at| json!({ "folder": format!("s{at:03}"), "source": "inferred" })),
        );
        profile["roots"]["used"] =
            json!({ "count": 100, "total": 152, "truncated": true, "roots": used });
    });

    let read = Profile::read(&passed).map(|profile| profile.roots.passed_over.total());
    assert_eq!(read, Ok(150));
}
