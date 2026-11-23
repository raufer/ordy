// SPDX-License-Identifier: MIT OR Apache-2.0
//! The roots of a codebase by hand: given, inferred and stated, the order of the projects, a folder found twice, and each refusal with its text.

use super::{Project, Root, Source, States, Unfound, roots};

/// Returns the root `folder`, of the source `source`.
fn root(folder: &str, source: Source) -> Root {
    Root {
        folder: folder.to_owned(),
        source,
    }
}

/// Returns the project at `folder`, whose file says nothing of its roots.
const fn project(folder: &str) -> Project<'_> {
    Project {
        folder,
        states: States::Nothing,
    }
}

/// Returns the source of a root that the project at `folder` states.
fn stated(folder: &str) -> Source {
    Source::Stated(format!("{folder}/pyproject.toml"))
}

/// Where roots are given, they are the codebase's roots, in the order given, each once, and no project is read.
///
/// Scenario: a codebase holds `app.py`, `src/kit/tool.py` and `lib/x.py`. The roots `src`, the top and `src` again are given, with the project `lib` given twice, its roots unread. Then a codebase whose two files both stand at the top, so that no folder holds a file, is read with the top given.
///
/// Expected behavior:
/// - the roots are `src` and then the top, each given, and `src` once;
/// - the project is not read: nothing is refused, and no root is inferred;
/// - the one root of the second codebase is the top, given.
#[test]
fn where_roots_are_given_they_are_the_roots_in_the_order_given_each_once() {
    let files = ["app.py", "src/kit/tool.py", "lib/x.py"];
    let unread = Project {
        folder: "lib",
        states: States::Unread,
    };

    let found = roots(&files, &["src", ".", "src"], &[unread.clone(), unread]);
    let at_the_top = roots(&["a.py", "b.py"], &["."], &[]);

    let expected = vec![root("src", Source::Given), root(".", Source::Given)];
    assert_eq!(found, Ok(expected));
    assert_eq!(at_the_top, Ok(vec![root(".", Source::Given)]));
}

/// A given root under which no file of the codebase stands is refused, the first of them in the order given.
///
/// Scenario: the members are 5 lists of given roots, for a codebase that holds `src/kit/tool.py` alone, and one for a codebase of no file: `src` and then `lib` and `gone`, neither of which holds a file; `sr`, whose name only opens the folder's; `src/`, written with a slash after it; `src/kit/tool.py`, a file; `src/kit`, a folder under a folder; and the top, for the codebase of no file.
///
/// Expected behavior:
/// - the first list is refused with `lib`, the first of its two;
/// - `sr`, `src/` and the file are each refused, with the root as it was given;
/// - `src/kit` is a root;
/// - the top is refused for the codebase of no file.
#[test]
fn a_given_root_under_which_no_file_stands_is_refused_with_the_first() {
    let files = ["src/kit/tool.py"];
    let given = |given: &[&str]| roots(&files, given, &[]);
    let refused = |root: &str| {
        Err(Unfound::Given {
            root: root.to_owned(),
        })
    };

    assert_eq!(given(&["src", "lib", "gone"]), refused("lib"));
    for none in ["sr", "src/", "src/kit/tool.py"] {
        assert_eq!(given(&[none]), refused(none), "{none}");
    }
    assert_eq!(
        given(&["src/kit"]),
        Ok(vec![root("src/kit", Source::Given)])
    );
    assert_eq!(roots(&[], &["."], &[]), refused("."));
}

/// Where no root is given, each project's root is inferred: its `src` where a file of its own stands under it, and its own folder otherwise.
///
/// Scenario: a codebase holds `app.py` at the top; `lib/src/kit/tool.py` and `lib/tests/test_tool.py`; `svc/svc/main.py`, in a folder of its project's own name; `out/a.py` and `out/src/in/x.py`; and no root is given. The projects are given out of their order: `svc`, `out/src/in`, `lib` and `out`. Then a codebase of no file is read, with no project.
///
/// Expected behavior:
/// - the roots are, in this order, the top, `lib/src`, `out`, `out/src/in` and `svc`, each inferred: the top first, though it was not given as a project, and then the projects in the order of their paths;
/// - `lib` gives its `src`, under which a file of its own stands;
/// - `svc` gives its own folder, and not the folder of its name;
/// - `out` gives its own folder: the one file under its `src` is of the deeper project, which gives its own folder too;
/// - the codebase of no file has one root, the top, inferred.
#[test]
fn a_project_s_inferred_root_is_its_src_where_a_file_of_its_own_stands_under_it() {
    let files = [
        "app.py",
        "lib/src/kit/tool.py",
        "lib/tests/test_tool.py",
        "svc/svc/main.py",
        "out/a.py",
        "out/src/in/x.py",
    ];
    let projects = ["svc", "out/src/in", "lib", "out"].map(project);

    let found = roots(&files, &[], &projects);

    let inferred = |folder| root(folder, Source::Inferred);
    let expected = [".", "lib/src", "out", "out/src/in", "svc"].map(inferred);
    assert_eq!(found, Ok(expected.to_vec()));
    assert_eq!(roots(&[], &[], &[]), Ok(vec![inferred(".")]));
}

/// The top gives its root first, before a project whose path comes before the top's own name.
///
/// Scenario: a codebase holds `app.py` and `-old/a.py`, and no root is given. The one project is `-old`, whose path, compared character by character, comes before `.`, the name by which the top is written.
///
/// Expected behavior:
/// - the roots are the top and then `-old`, each inferred.
#[test]
fn the_top_gives_its_root_first_before_a_project_whose_path_comes_before_its_name() {
    let files = ["app.py", "-old/a.py"];

    let found = roots(&files, &[], &[project("-old")]);

    let inferred = |folder| root(folder, Source::Inferred);
    assert_eq!(found, Ok(vec![inferred("."), inferred("-old")]));
}

/// The top's own root is its `src` where a file of the top stands under it, and a file beside that folder stands under no root.
///
/// Scenario: a codebase holds `src/kit/tool.py` and `tests/test_tool.py`, with no project but the top, given as a project in one reading and not given in another, and no root given.
///
/// Expected behavior:
/// - in both readings the one root is `src`, inferred, so `tests/test_tool.py` stands under no root.
#[test]
fn the_top_s_root_is_its_src_where_a_file_of_the_top_stands_under_it() {
    let files = ["src/kit/tool.py", "tests/test_tool.py"];
    let expected = Ok(vec![root("src", Source::Inferred)]);

    assert_eq!(roots(&files, &[], &[]), expected);
    assert_eq!(roots(&files, &[], &[project(".")]), expected);
}

/// A project states its roots, each kept with the file that states it, and a folder that is found twice is one root at its first place.
///
/// Scenario: a codebase holds `shared/x.py`, `a/y.py` and `b/src/z.py`, and no root is given. The project `a` states the root `shared`; the project `b` states `shared` and then `b/src`; the top states nothing. Then the same files are read with the top alone given as a project, which states the root `shared`.
///
/// Expected behavior:
/// - the roots are the top, inferred; `shared`, stated by `a/pyproject.toml`, at its first place; and `b/src`, stated by `b/pyproject.toml`;
/// - `shared` is one root, though two projects state it, and `a`, which states its roots, gives none by inference;
/// - where the top states its root, the one root is `shared`, stated by `pyproject.toml`: the top is one project, and nothing is inferred for it beside.
#[test]
fn a_project_states_its_roots_and_a_folder_found_twice_is_one_root_at_its_first_place() {
    let files = ["shared/x.py", "a/y.py", "b/src/z.py"];
    let states = |folder, roots: &[&'static str]| Project {
        folder,
        states: States::Roots(roots.to_vec()),
    };
    let projects = [states("b", &["shared", "b/src"]), states("a", &["shared"])];

    let found = roots(&files, &[], &projects);
    let of_the_top = roots(&files, &[], &[states(".", &["shared"])]);

    let expected = vec![
        root(".", Source::Inferred),
        root("shared", stated("a")),
        root("b/src", stated("b")),
    ];
    assert_eq!(found, Ok(expected));
    let by_the_top = Source::Stated("pyproject.toml".to_owned());
    assert_eq!(of_the_top, Ok(vec![root("shared", by_the_top)]));
}

/// A stated root that holds no file, and a project whose roots cannot be read, are refused, the first in the order of the projects.
///
/// Scenario: a codebase holds `a/x.py` and `b/y.py`, and no root is given. The members are 3 lists of projects: `a` states the roots `a` and `gone`; `b` states what cannot be read; and `b` states what cannot be read while `a` states `gone`.
///
/// Expected behavior:
/// - the first is refused as a stated root that holds no file, with the project `a` and the root `gone`;
/// - the second is refused as a project whose roots cannot be read, with `b`;
/// - the third is refused for `a`, which comes first in the order of the paths, and not for `b`.
#[test]
fn a_stated_root_that_holds_no_file_and_roots_that_cannot_be_read_are_refused() {
    let files = ["a/x.py", "b/y.py"];
    let states = |roots: &[&'static str]| Project {
        folder: "a",
        states: States::Roots(roots.to_vec()),
    };
    let unread = Project {
        folder: "b",
        states: States::Unread,
    };
    let gone = Unfound::Stated {
        project: "a".to_owned(),
        root: "gone".to_owned(),
    };

    let first = roots(&files, &[], &[states(&["a", "gone"])]);
    let second = roots(&files, &[], std::slice::from_ref(&unread));
    let third = roots(&files, &[], &[unread, states(&["gone"])]);

    assert_eq!(first, Err(gone.clone()));
    let project = "b".to_owned();
    assert_eq!(second, Err(Unfound::Unread { project }));
    assert_eq!(third, Err(gone));
}

/// A project's folder given twice is refused, the first in the order of the projects, whatever each states and in whichever order they are given.
///
/// Scenario: a codebase holds `lib/x/a.py` and `svc/b.py`, and no root is given. The members are 4 lists of projects: `lib` stating the root `lib/x` and then `lib` stating nothing; the same two in the other order; the top given twice, with `svc` and `lib` each twice after it; and `svc` twice with `lib` once, `lib` stating what cannot be read.
///
/// Expected behavior:
/// - the first two are refused as a project given twice, with `lib`, in both orders;
/// - the third is refused with the top, which comes first in the order;
/// - the fourth is refused with `svc`, given twice, and not for `lib`, whose roots cannot be read and which comes before it: a project given twice is looked for before any project is read.
#[test]
fn a_project_s_folder_given_twice_is_refused_with_the_first_in_order() {
    let files = ["lib/x/a.py", "svc/b.py"];
    let states = Project {
        folder: "lib",
        states: States::Roots(vec!["lib/x"]),
    };
    let unread = Project {
        folder: "lib",
        states: States::Unread,
    };
    let twice = |project: &str| {
        Err(Unfound::Twice {
            project: project.to_owned(),
        })
    };
    let all = ["svc", "lib", ".", "lib", ".", "svc"].map(project);

    assert_eq!(
        roots(&files, &[], &[states.clone(), project("lib")]),
        twice("lib")
    );
    assert_eq!(roots(&files, &[], &[project("lib"), states]), twice("lib"));
    assert_eq!(roots(&files, &[], &all), twice("."));
    let later = [project("svc"), unread, project("svc")];
    assert_eq!(roots(&files, &[], &later), twice("svc"));
}

/// Each reason why a codebase has no roots says what happened and what to do.
///
/// Scenario: each of the four reasons is written as text, with a project and a root that differ from one another.
///
/// Expected behavior:
/// - each text is exactly the one below, the project and the root each in its own place, and its last sentence saying what to give or to mend.
#[test]
fn each_reason_why_a_codebase_has_no_roots_says_what_happened_and_what_to_do() {
    let (project, root) = ("svc".to_owned(), "svc/lib".to_owned());
    let reasons = [
        Unfound::Given { root: root.clone() },
        Unfound::Stated {
            project: project.clone(),
            root,
        },
        Unfound::Unread {
            project: project.clone(),
        },
        Unfound::Twice { project },
    ];

    let texts = reasons.map(|reason| reason.to_string());

    assert_eq!(
        texts,
        [
            "The root `svc/lib` was given, and no file of the codebase stands under it. Give a folder that holds a file that ends in `.py`, or give no root.",
            "The project `svc` states the root `svc/lib`, and no file of the codebase stands under it. Mend the project's `pyproject.toml`, or give the roots.",
            "What the project `svc` states of its roots cannot be read from its `pyproject.toml`. Give the roots.",
            "The project `svc` is given twice. Give each project of the tree once.",
        ]
    );
}
