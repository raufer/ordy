// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what finding roots gives, kept by project: the roots as given, each project with the roots that it gives, a root that two projects give, and the three lists read from it, against 1.16 to 1.20 and 1.32 of `docs/spec/graph.md`.

use crate::written::{
    Dropped, Found, Passed, Project, Root, Rooted, Source, States, TOP, Why, roots,
};

use super::owned;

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

/// Returns the project at `folder`, whose file says `states`.
fn project(folder: &str, states: States) -> Project {
    Project {
        folder: folder.to_owned(),
        states,
    }
}

/// Returns the project at `project` as its roots are found: it gives `roots`, drops `dropped`, and is passed over for `passed`, where there is one.
fn rooted(project: &str, roots: Vec<Root>, dropped: &[&str], passed: Option<Why>) -> Rooted {
    Rooted {
        project: project.to_owned(),
        roots,
        dropped: owned(dropped),
        passed,
    }
}

/// Where roots are given, what is found is those roots, in the order given and each once, and no project (1.16).
///
/// Scenario: the codebase holds `lib/a.py` and `src/shop/__init__.py`, under a project at the top that states the root `src`, and a project at `lib` whose file is invalid. Its roots are found with `lib`, the top and `lib` again given.
///
/// Expected behavior:
/// - what is found is the roots given, `lib` and then the top, `lib` once, and no project;
/// - the roots read from it are those two, each given;
/// - no stated root is dropped, and no project is passed over.
#[test]
fn roots_that_are_given_are_kept_as_given_each_once_and_no_project_is_kept() {
    let files = owned(&["lib/a.py", "src/shop/__init__.py"]);
    let projects = [
        project(TOP, States::Roots(owned(&["src"]))),
        project("lib", States::Invalid),
    ];

    let found = roots(&files, &owned(&["lib", TOP, "lib"]), &projects).unwrap();

    let given = |folder: &str| Root {
        folder: folder.to_owned(),
        source: Source::Given,
    };
    assert_eq!(found, Found::Given(owned(&["lib", TOP])));
    assert_eq!(found.roots(), [given("lib"), given(TOP)]);
    assert_eq!((found.dropped(), found.passed()), (Vec::new(), Vec::new()));
}

/// Where no root is given, each project is kept, the top first and then in the order of their paths, with the roots that it gives, the roots that it dropped, and why it was passed over (1.17 to 1.19, 1.32).
///
/// Scenario: the codebase holds `-old/a.py`, `main.py`, `packages/alpha/src/alpha/__init__.py`, `packages/beta/b.py` and `tools/src/gen.py`. Its projects are given in another order than their paths': `tools`, whose file is of a form not read; `packages/beta`, whose file is invalid; `packages/alpha`, which states `packages/alpha/src`, `packages/alpha/gone` and `packages/alpha/src` again; and `-old`, which states nothing. The top is given as no project.
///
/// Expected behavior:
/// - the projects stand the top first, then `-old`, `packages/alpha`, `packages/beta` and `tools`, and the top is kept though it was not given;
/// - the top and `-old` each give their own folder, inferred, drop nothing and are not passed over;
/// - `packages/alpha` gives `packages/alpha/src` once, stated by `packages/alpha/pyproject.toml`, and drops `packages/alpha/gone`;
/// - `packages/beta` gives its own folder, inferred, and is passed over for an invalid file;
/// - `tools` gives `tools/src`, inferred, and is passed over for a form not read.
#[test]
fn each_project_is_kept_in_its_order_with_what_it_gives_drops_and_why_it_is_passed_over() {
    let files = owned(&[
        "-old/a.py",
        "main.py",
        "packages/alpha/src/alpha/__init__.py",
        "packages/beta/b.py",
        "tools/src/gen.py",
    ]);
    let alpha = [
        "packages/alpha/src",
        "packages/alpha/gone",
        "packages/alpha/src",
    ];
    let projects = [
        project("tools", States::NotRead),
        project("packages/beta", States::Invalid),
        project("packages/alpha", States::Roots(owned(&alpha))),
        project("-old", States::Nothing),
    ];

    let found = roots(&files, &[], &projects);

    let stated = vec![stated(
        "packages/alpha/src",
        "packages/alpha/pyproject.toml",
    )];
    let beta = vec![inferred("packages/beta")];
    let expected = vec![
        rooted(TOP, vec![inferred(TOP)], &[], None),
        rooted("-old", vec![inferred("-old")], &[], None),
        rooted("packages/alpha", stated, &["packages/alpha/gone"], None),
        rooted("packages/beta", beta, &[], Some(Why::Invalid)),
        rooted(
            "tools",
            vec![inferred("tools/src")],
            &[],
            Some(Why::NotRead),
        ),
    ];
    assert_eq!(found, Ok(Found::Projects(expected)));
}

/// A project lists each root that it gives, also one that an earlier project gives, and the codebase holds that root once, at its first place (1.20).
///
/// Scenario: the codebase holds `common/kit.py` and `svc/x.py`. The top states `common`; the project `svc` states `common` and then `svc`; and the project `common` states nothing.
///
/// Expected behavior:
/// - the top gives `common`, stated by `pyproject.toml`; `common` gives its own folder, inferred; and `svc` gives `common` and then `svc`, each stated by `svc/pyproject.toml`: each lists the root though an earlier project gives it;
/// - the roots read from it are `common`, stated by `pyproject.toml`, and then `svc`, stated by `svc/pyproject.toml`: `common` once, with the source that it has at its first place.
#[test]
fn a_project_lists_a_root_that_an_earlier_project_gives_and_the_codebase_holds_it_once() {
    let files = owned(&["common/kit.py", "svc/x.py"]);
    let projects = [
        project("svc", States::Roots(owned(&["common", "svc"]))),
        project("common", States::Nothing),
        project(TOP, States::Roots(owned(&["common"]))),
    ];

    let found = roots(&files, &[], &projects).unwrap();

    let by_svc = |folder| stated(folder, "svc/pyproject.toml");
    let by_the_top = stated("common", "pyproject.toml");
    let expected = vec![
        rooted(TOP, vec![by_the_top.clone()], &[], None),
        rooted("common", vec![inferred("common")], &[], None),
        rooted("svc", vec![by_svc("common"), by_svc("svc")], &[], None),
    ];
    assert_eq!(found, Found::Projects(expected));
    assert_eq!(found.roots(), [by_the_top, by_svc("svc")]);
}

/// The stated roots dropped and the projects passed over are read by project, in the order of the projects, each root dropped in the order stated (1.19, 1.32).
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
        rooted(TOP, vec![inferred(TOP)], &["gone", "none"], None),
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
    assert_eq!(dropped, [of(TOP, "gone"), of(TOP, "none"), of("b", "lost")]);
    assert_eq!(passed, [over("a", Why::Invalid), over("c", Why::NotRead)]);
    let expected = [
        vec![inferred(TOP), inferred("a")],
        b,
        vec![inferred("c/src")],
    ]
    .concat();
    assert_eq!(roots, expected);
}
