// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of which entries of a tree are the codebase's files, and of how its roots are found, each against a statement of section 1 of `docs/spec/graph.md`.

use crate::written::{
    Entry, Found, Left, Passed, Project, Root, Source, Stands, States, TOP, Unfound, Why, held,
    roots,
};

use super::owned;

/// Returns the project at `folder`, whose file says `states`.
fn project(folder: &str, states: States) -> Project {
    Project {
        folder: folder.to_owned(),
        states,
    }
}

/// Returns the root `folder`, given.
fn given(folder: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Given,
    }
}

/// Returns the roots `folders`, each inferred.
fn inferred(folders: &[&str]) -> Vec<Root> {
    folders
        .iter()
        .map(|&folder| Root {
            folder: folder.to_owned(),
            source: Source::Inferred,
        })
        .collect()
}

/// Returns the root `folder` that the file `states` states.
fn stated(folder: &str, states: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Stated(states.to_owned()),
    }
}

/// The codebase's files are the tree's files that end in `.py`, and a link, a nested tree and such a file whose path is no text are left out, each with why, whatever order the entries were given in.
///
/// Scenario: a tree gives eleven entries: the files `a.py`, `pkg/__init__.py`, `b.pyi`, `notes.txt` and `data.npy`, whose name ends in `py` with no dot before it; `.py` and `pkg/.py`, each named `.py` alone; a link at `link.py`; a nested tree at `vendor`; and two files whose names are no UTF-8, one that ends in `.py` and one that ends in `.txt`. They are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - the codebase's files are `a.py` and `pkg/__init__.py`, in the order of their paths;
/// - left out are the file whose path is no text and ends in `.py`, the link and the nested tree, in the order of their paths, each with which it is;
/// - the stub, the text file, `data.npy`, the two files named `.py` alone and the file of no text that ends in `.txt` are neither;
/// - the entries given in the reverse order are read alike.
#[test]
fn the_codebase_s_files_are_the_tree_s_files_that_end_in_py_and_a_link_and_a_nested_tree_are_left_out()
 {
    let no_text = |ending: &[u8]| [&b"caf\xe9"[..], ending].concat();
    let mut entries = vec![
        Entry::at("a.py", Stands::File),
        Entry::at("pkg/__init__.py", Stands::File),
        Entry::at("b.pyi", Stands::File),
        Entry::at("notes.txt", Stands::File),
        Entry::at("data.npy", Stands::File),
        Entry::at(".py", Stands::File),
        Entry::at("pkg/.py", Stands::File),
        Entry::at("link.py", Stands::Link),
        Entry::at("vendor", Stands::Nested),
        Entry {
            path: no_text(b".py"),
            stands: Stands::File,
        },
        Entry {
            path: no_text(b".txt"),
            stands: Stands::File,
        },
    ];

    let read = held(&entries);
    entries.reverse();
    let otherwise = held(&entries);

    assert_eq!(read.files, owned(&["a.py", "pkg/__init__.py"]));
    assert_eq!(
        read.left_out,
        [
            (no_text(b".py"), Left::NotText),
            (b"link.py".to_vec(), Left::Link),
            (b"vendor".to_vec(), Left::Nested),
        ]
    );
    assert_eq!(read, otherwise);
}

/// Returns what finding roots gives where no project is passed over: `roots`, and nothing passed.
fn alone(roots: Vec<Root>) -> Found {
    Found {
        roots,
        passed: Vec::new(),
    }
}

/// Roots that are given are the codebase's roots, in the order given and each once, and nothing is stated or inferred beside them, were it one root alone, a project whose roots cannot be read among what is passed over.
///
/// Scenario: the codebase holds `lib/a.py` and `src/shop/__init__.py`, under a project at the top that states the root `src`, and a project at `lib` whose roots cannot be read. Its roots are asked with `lib`, the top and `lib` again given; and again with `lib` alone given.
///
/// Expected behavior:
/// - with three given, the roots are `lib` and then the top, each given: the second `lib` is no second root, `src` is no root, and the invalid project is not passed over, its file being read for nothing;
/// - with `lib` alone given, it is the one root: no root is stated or inferred beside one that is given.
#[test]
fn roots_that_are_given_are_the_roots_in_the_order_given_and_nothing_beside_them() {
    let files = owned(&["lib/a.py", "src/shop/__init__.py"]);
    let projects = [
        project(TOP, States::Roots(owned(&["src"]))),
        project("lib", States::Unread),
    ];

    let three = roots(&files, &owned(&["lib", TOP, "lib"]), &projects);
    let one = roots(&files, &owned(&["lib"]), &projects);

    assert_eq!(three, Ok(alone(vec![given("lib"), given(TOP)])));
    assert_eq!(one, Ok(alone(vec![given("lib")])));
}

/// Where no root is given, each project gives its own roots, the top first and then the projects in the order of their paths: those that it states, with the file that states them, or the one inferred from its own files.
///
/// Scenario: the codebase holds `-old/a.py`, `packages/alpha/src/alpha/__init__.py`, `packages/beta/beta/__init__.py` and `tools/gen.py`. A project at the top states nothing, and nor does the project `-old`, whose path comes before the top's as text; the project `packages/alpha` states the root `packages/alpha/src`; and the project `packages/beta` states the root `packages/beta`. The projects are given with the top last.
///
/// Expected behavior:
/// - the roots are the top, inferred; `-old`, inferred; `packages/alpha/src`, stated by `packages/alpha/pyproject.toml`; and `packages/beta`, stated by `packages/beta/pyproject.toml`: the top stands first whatever its path, and its own files are `tools/gen.py` alone, so no folder `src` is inferred for it.
#[test]
fn each_project_gives_the_roots_that_it_states_or_the_one_inferred_from_its_own_files() {
    let files = owned(&[
        "-old/a.py",
        "packages/alpha/src/alpha/__init__.py",
        "packages/beta/beta/__init__.py",
        "tools/gen.py",
    ]);
    let projects = [
        project("packages/beta", States::Roots(owned(&["packages/beta"]))),
        project(
            "packages/alpha",
            States::Roots(owned(&["packages/alpha/src"])),
        ),
        project("-old", States::Nothing),
        project(TOP, States::Nothing),
    ];

    let found = roots(&files, &[], &projects);

    let [top, old] = [TOP, "-old"].map(|folder| inferred(&[folder]).remove(0));
    assert_eq!(
        found,
        Ok(alone(vec![
            top,
            old,
            stated("packages/alpha/src", "packages/alpha/pyproject.toml"),
            stated("packages/beta", "packages/beta/pyproject.toml"),
        ]))
    );
}

/// A project at the top that states its roots gives those alone: nothing is inferred for the top beside them.
///
/// Scenario: the codebase holds `lib/shop/__init__.py` and `tools/gen.py`, under one project, at the top, whose file states the root `lib`.
///
/// Expected behavior:
/// - the one root is `lib`, stated by `pyproject.toml`: the top's own folder, which would be inferred for a top that states nothing, is no root.
#[test]
fn a_top_that_states_its_roots_gives_those_alone() {
    let files = owned(&["lib/shop/__init__.py", "tools/gen.py"]);
    let projects = [project(TOP, States::Roots(owned(&["lib"])))];

    let found = roots(&files, &[], &projects);

    assert_eq!(found, Ok(alone(vec![stated("lib", "pyproject.toml")])));
}

/// A project's inferred root is its folder `src` where a file of its own stands under it, and its own folder otherwise, a folder of the project's own name being no root.
///
/// Scenario: the members are nine codebases, each with the roots that 1.18 of the graph page infers: a project at the top with `src/shop/__init__.py` and a test beside it; one with the package `shop/__init__.py` at its top; one with `shop/main.py` in a folder with no `__init__.py`; one with both `src/a.py` and `shop/lib/b.py`; one with `srcc/a.py`, in a folder whose name only begins with `src`; a tree with no project and the file `a.py`; a tree with no project and no file; a project at `packages/alpha` that holds `src/alpha/x.py`, under a top with no file of its own; and a project `app` whose folder `src` is itself a project, which holds `lib/x.py`.
///
/// Expected behavior:
/// - the first infers `src` alone, and the fourth too: the project's own folder is no root beside its `src`;
/// - the second, the third and the fifth infer the project's own folder, the top: neither a package of any name nor a folder with no `__init__.py` is a root, and `srcc` is no `src`;
/// - the tree with no project infers its top, with a file and with none;
/// - the eighth infers the top, and then `packages/alpha/src`;
/// - the last infers the top, then `app` for `app`, no file of its own standing under its `src`, and then `app/src` for the project inside, which has no `src` of its own.
#[test]
fn a_project_s_inferred_root_is_its_src_where_a_file_of_its_own_stands_under_it_and_its_folder_otherwise()
 {
    let top = [project(TOP, States::Nothing)];
    let alpha = [project("packages/alpha", States::Nothing)];
    let nested = [
        project("app", States::Nothing),
        project("app/src", States::Nothing),
    ];
    let members: [(&[&str], &[Project], &[&str]); 9] = [
        (
            &["src/shop/__init__.py", "tests/test_shop.py"],
            &top,
            &["src"],
        ),
        (&["shop/__init__.py", "tests/test_shop.py"], &top, &[TOP]),
        (&["shop/main.py"], &top, &[TOP]),
        (&["shop/lib/b.py", "src/a.py"], &top, &["src"]),
        (&["srcc/a.py"], &top, &[TOP]),
        (&["a.py"], &[], &[TOP]),
        (&[], &[], &[TOP]),
        (
            &["packages/alpha/src/alpha/x.py"],
            &alpha,
            &[TOP, "packages/alpha/src"],
        ),
        (&["app/src/lib/x.py"], &nested, &[TOP, "app", "app/src"]),
    ];

    let found = members.map(|(files, projects, _)| roots(&owned(files), &[], projects));

    for ((files, _, expected), found) in members.iter().zip(found) {
        assert_eq!(found, Ok(alone(inferred(expected))), "{files:?}");
    }
}

/// A root that is given and holds no file of the codebase leaves the codebase with no roots, named as given, and nothing is inferred in its place.
///
/// Scenario: the codebase holds `src/shop/__init__.py`, and its roots are asked with `srcc` given after `src`. Then two more are asked: a codebase that holds `srcc/a.py` alone, with `src` given, whose name only begins the folder's; and a codebase of no file, with the top given.
///
/// Expected behavior:
/// - the first has no roots, by the given root `srcc`;
/// - the second has none, by the given root `src`, under which `srcc/a.py` does not stand;
/// - the last has none, by the given top, under which no file stands.
#[test]
fn a_root_that_is_given_and_names_nothing_leaves_no_roots() {
    let no_root = |root: &str| Err(Unfound::Given(root.to_owned()));

    let given = roots(
        &owned(&["src/shop/__init__.py"]),
        &owned(&["src", "srcc"]),
        &[],
    );
    let begins = roots(&owned(&["srcc/a.py"]), &owned(&["src"]), &[]);
    let empty = roots(&[], &owned(&[TOP]), &[]);

    assert_eq!(given, no_root("srcc"));
    assert_eq!(begins, no_root("src"));
    assert_eq!(empty, no_root(TOP));
}

/// A project whose file states a root that holds no file, whose file is invalid, or whose file is of a form not read, is passed over: its root is inferred from its own files, none that its file states is taken, and it is kept with why.
///
/// Scenario: the codebase holds `src/shop/__init__.py` and `lib/x.py`. Its roots are asked with a project at the top that states the roots `src` and `nowhere`; whose file is invalid; and whose file is of a form not read. Then they are asked with a project at the top that states `src`, beside a project at `lib` whose file is invalid.
///
/// Expected behavior:
/// - the first three each give the one root `src`, inferred, and pass the top over: for the root `nowhere`, which holds no file, `src` that it also states not being taken as stated; for an invalid file; and for a form not read;
/// - the last gives `src`, stated by `pyproject.toml`, and then `lib`, inferred, and passes `lib` over for its invalid file.
#[test]
fn a_project_whose_file_cannot_be_used_is_passed_over_and_its_root_inferred() {
    let files = owned(&["lib/x.py", "src/shop/__init__.py"]);
    let at_the_top = |states| [project(TOP, states)];
    let passed = |project: &str, why: Why| Passed {
        project: project.to_owned(),
        why,
    };
    let inferring = |why: Why| {
        Ok(Found {
            roots: inferred(&["src"]),
            passed: vec![passed(TOP, why)],
        })
    };

    let empty = roots(
        &files,
        &[],
        &at_the_top(States::Roots(owned(&["src", "nowhere"]))),
    );
    let invalid = roots(&files, &[], &at_the_top(States::Unread));
    let not_read = roots(&files, &[], &at_the_top(States::NotRead));
    let beside = roots(
        &files,
        &[],
        &[
            project(TOP, States::Roots(owned(&["src"]))),
            project("lib", States::Unread),
        ],
    );

    assert_eq!(empty, inferring(Why::Empty("nowhere".to_owned())));
    assert_eq!(invalid, inferring(Why::Invalid));
    assert_eq!(not_read, inferring(Why::NotRead));
    let mut roots = vec![stated("src", "pyproject.toml")];
    roots.extend(inferred(&["lib"]));
    assert_eq!(
        beside,
        Ok(Found {
            roots,
            passed: vec![passed("lib", Why::Invalid)],
        })
    );
}
