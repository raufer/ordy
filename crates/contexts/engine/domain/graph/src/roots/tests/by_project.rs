// SPDX-License-Identifier: MIT OR Apache-2.0
//! What finding roots gives, kept by project, by hand: the roots as given, each project with the roots that it gives, a root that two projects give, and the three lists read from it.

use crate::{Dropped, Found, Passed, Project, Root, Rooted, Source, States, Why, roots};

/// Returns the root `folder`, inferred.
fn inferred(folder: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Inferred,
    }
}

/// Returns the root `folder`, stated by the file at `file`.
fn stated(folder: &str, file: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Stated(file.to_owned()),
    }
}

/// Returns the project at `project` as its roots are found: it gives `roots`, drops `dropped`, and is passed over for `passed`, where there is one.
fn rooted(project: &str, roots: Vec<Root>, dropped: &[&str], passed: Option<Why>) -> Rooted {
    Rooted {
        project: project.to_owned(),
        roots,
        dropped: dropped.iter().map(|root| (*root).to_owned()).collect(),
        passed,
    }
}

/// Where roots are given, what is found is those roots, in the order given and each once, and no project.
///
/// Scenario: a codebase holds `app.py`, `src/kit/tool.py` and `lib/x.py`. The roots `src`, the top and `src` again are given, beside the project `lib`, whose file is invalid.
///
/// Expected behavior:
/// - what is found is the roots given, `src` and then the top, `src` once, and no project;
/// - the roots read from it are those two, each given;
/// - no stated root is dropped, and no project is passed over.
#[test]
fn where_roots_are_given_they_are_kept_as_given_each_once_and_no_project_is_kept() {
    let files = ["app.py", "src/kit/tool.py", "lib/x.py"];
    let invalid = Project {
        folder: "lib",
        states: States::Invalid,
    };

    let found = roots(&files, &["src", ".", "src"], &[invalid]).unwrap();

    let given = |folder: &str| Root {
        folder: folder.to_owned(),
        source: Source::Given,
    };
    assert_eq!(found, Found::Given(vec!["src".to_owned(), ".".to_owned()]));
    assert_eq!(found.roots(), [given("src"), given(".")]);
    assert_eq!((found.dropped(), found.passed()), (Vec::new(), Vec::new()));
}

/// Where no root is given, each project is kept, the top first and then in the order of their paths, with the roots that it gives, the roots that it dropped, and why it was passed over.
///
/// Scenario: a codebase holds `-old/a.py`, `app.py`, `lib/src/kit/tool.py`, `svc/x.py` and `tool/src/t.py`. Its projects are given in another order than their paths': `tool`, whose file is of a form not read; `svc`, whose file is invalid; `lib`, which states `lib/src`, `lib/gone` and `lib/src` again; and `-old`, which states nothing. The top is given as no project.
///
/// Expected behavior:
/// - the projects stand the top first, then `-old`, `lib`, `svc` and `tool`, and the top is kept though it was not given;
/// - the top and `-old` each give their own folder, inferred, drop nothing and are not passed over;
/// - `lib` gives `lib/src` once, stated by `lib/pyproject.toml`, and drops `lib/gone`;
/// - `svc` gives its own folder, inferred, and is passed over for an invalid file;
/// - `tool` gives `tool/src`, inferred, and is passed over for a form not read.
#[test]
fn each_project_is_kept_in_its_order_with_what_it_gives_drops_and_why_it_is_passed_over() {
    let files = [
        "-old/a.py",
        "app.py",
        "lib/src/kit/tool.py",
        "svc/x.py",
        "tool/src/t.py",
    ];
    let says = |folder, states| Project { folder, states };
    let projects = [
        says("tool", States::NotRead),
        says("svc", States::Invalid),
        says("lib", States::Roots(vec!["lib/src", "lib/gone", "lib/src"])),
        says("-old", States::Nothing),
    ];

    let found = roots(&files, &[], &projects);

    let lib = vec![stated("lib/src", "lib/pyproject.toml")];
    let expected = vec![
        rooted(".", vec![inferred(".")], &[], None),
        rooted("-old", vec![inferred("-old")], &[], None),
        rooted("lib", lib, &["lib/gone"], None),
        rooted("svc", vec![inferred("svc")], &[], Some(Why::Invalid)),
        rooted("tool", vec![inferred("tool/src")], &[], Some(Why::NotRead)),
    ];
    assert_eq!(found, Ok(Found::Projects(expected)));
}

/// A project lists each root that it gives, also one that an earlier project gives, and the codebase holds that root once, at its first place.
///
/// Scenario: a codebase holds `shared/kit.py` and `a/x.py`. The top states `shared`; the project `a` states `shared` and then `a`; and the project `shared` states nothing.
///
/// Expected behavior:
/// - the top gives `shared`, stated by `pyproject.toml`; `a` gives `shared` and then `a`, each stated by `a/pyproject.toml`; and `shared` gives its own folder, inferred: each lists the root though an earlier project gives it;
/// - the roots read from it are `shared`, stated by `pyproject.toml`, and then `a`, stated by `a/pyproject.toml`: `shared` once, with the source that it has at its first place.
#[test]
fn a_project_lists_a_root_that_an_earlier_project_gives_and_the_codebase_holds_it_once() {
    let files = ["shared/kit.py", "a/x.py"];
    let says = |folder, states| Project { folder, states };
    let projects = [
        says("shared", States::Nothing),
        says("a", States::Roots(vec!["shared", "a"])),
        says(".", States::Roots(vec!["shared"])),
    ];

    let found = roots(&files, &[], &projects).unwrap();

    let by_a = |folder| stated(folder, "a/pyproject.toml");
    let by_the_top = stated("shared", "pyproject.toml");
    let expected = vec![
        rooted(".", vec![by_the_top.clone()], &[], None),
        rooted("a", vec![by_a("shared"), by_a("a")], &[], None),
        rooted("shared", vec![inferred("shared")], &[], None),
    ];
    assert_eq!(found, Found::Projects(expected));
    assert_eq!(found.roots(), [by_the_top, by_a("a")]);
}

/// The stated roots dropped and the projects passed over are read by project, in the order of the projects, each root dropped in the order stated.
///
/// Scenario: what is found is written out: the top, which gives itself and drops `gone` and then `none`; `a`, which gives itself and is passed over for an invalid file; `b`, which gives `b/src`, stated by `b/pyproject.toml`, and drops `lost`; and `c`, which gives `c/src` and is passed over for a form not read.
///
/// Expected behavior:
/// - the stated roots dropped are `gone` and then `none`, of the top, and then `lost`, of `b`;
/// - the projects passed over are `a`, for an invalid file, and then `c`, for a form not read;
/// - the roots are the top, `a`, `b/src` and `c/src`, each with the source that its project gives it.
#[test]
fn the_roots_dropped_and_the_projects_passed_over_are_read_in_the_order_of_the_projects() {
    let b = vec![stated("b/src", "b/pyproject.toml")];
    let found = Found::Projects(vec![
        rooted(".", vec![inferred(".")], &["gone", "none"], None),
        rooted("a", vec![inferred("a")], &[], Some(Why::Invalid)),
        rooted("b", b.clone(), &["lost"], None),
        rooted("c", vec![inferred("c/src")], &[], Some(Why::NotRead)),
    ]);

    let (dropped, passed, roots) = (found.dropped(), found.passed(), found.roots());

    let of = |project: &str, root: &str| Dropped {
        project: project.to_owned(),
        root: root.to_owned(),
    };
    let over = |project: &str, why| Passed {
        project: project.to_owned(),
        why,
    };
    assert_eq!(dropped, [of(".", "gone"), of(".", "none"), of("b", "lost")]);
    assert_eq!(passed, [over("a", Why::Invalid), over("c", Why::NotRead)]);
    let expected = [
        vec![inferred("."), inferred("a")],
        b,
        vec![inferred("c/src")],
    ]
    .concat();
    assert_eq!(roots, expected);
}
