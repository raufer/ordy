// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of which entries of a tree are the codebase's files, and of how its roots are found, each against a statement of section 1 of `docs/spec/graph.md`.

use crate::written::{
    Entry, Left, Project, Root, Source, Stands, States, TOP, Unfound, held, roots,
};

use super::owned;

/// Returns the project at `folder`, of the name `name` where it is not
/// empty, whose file says `states`.
fn project(folder: &str, name: &str, states: States) -> Project {
    Project {
        folder: folder.to_owned(),
        name: (!name.is_empty()).then(|| name.to_owned()),
        states,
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

/// Returns the root `folder` that the `pyproject.toml` of `project` states.
fn stated(folder: &str, project: &str) -> Root {
    Root {
        folder: folder.to_owned(),
        source: Source::Stated(format!("{project}/pyproject.toml")),
    }
}

/// The codebase's files are the tree's files that end in `.py`, and a link, a nested tree and such a file whose path is no text are left out, each with why, whatever order the entries were given in.
///
/// Scenario: a tree gives eight entries: the files `a.py`, `pkg/__init__.py`, `b.pyi` and `notes.txt`; a link at `link.py`; a nested tree at `vendor`; and two files whose names are no UTF-8, one that ends in `.py` and one that ends in `.txt`. They are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - the codebase's files are `a.py` and `pkg/__init__.py`, in the order of their paths;
/// - left out are the file whose path is no text and ends in `.py`, the link and the nested tree, in the order of their paths, each with which it is;
/// - the stub, the text file and the file of no text that ends in `.txt` are neither;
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

/// Roots that are given are the codebase's roots, in the order given and each once, and nothing is stated or inferred beside them, a project whose roots cannot be read among them.
///
/// Scenario: the codebase holds `lib/a.py` and `src/shop/__init__.py`, under a project at the top that states the root `src`, and a project at `lib` whose roots cannot be read. Its roots are asked with `lib`, the top and `lib` again given.
///
/// Expected behavior:
/// - the roots are `lib` and then the top, each given: the second `lib` is no second root, `src` is no root, and the project that cannot be read refuses nothing.
#[test]
fn roots_that_are_given_are_the_roots_in_the_order_given_and_nothing_beside_them() {
    let files = owned(&["lib/a.py", "src/shop/__init__.py"]);
    let projects = [
        project(TOP, "shop", States::Roots(owned(&["src"]))),
        project("lib", "lib", States::Unread),
    ];

    let found = roots(&files, &owned(&["lib", TOP, "lib"]), &projects);

    let given = |folder: &str| Root {
        folder: folder.to_owned(),
        source: Source::Given,
    };
    assert_eq!(found, Ok(vec![given("lib"), given(TOP)]));
}

/// Where no root is given, each project gives its own roots, the top first and then the projects in the order of their paths: those that it states, with the file that states them, or those inferred from its own files.
///
/// Scenario: the codebase holds `packages/alpha/src/alpha/__init__.py`, `packages/beta/beta/__init__.py` and `tools/gen.py`. A project at the top states nothing; the project `packages/alpha` states the root `packages/alpha/src`; and the project `packages/beta` states the root `packages/beta`. The projects are given with the top last.
///
/// Expected behavior:
/// - the roots are the top, inferred; `packages/alpha/src`, stated by `packages/alpha/pyproject.toml`; and `packages/beta`, stated by `packages/beta/pyproject.toml`: the top's own files are `tools/gen.py` alone, so no folder `src` is inferred for it.
#[test]
fn each_project_gives_the_roots_that_it_states_or_those_inferred_from_its_own_files() {
    let files = owned(&[
        "packages/alpha/src/alpha/__init__.py",
        "packages/beta/beta/__init__.py",
        "tools/gen.py",
    ]);
    let projects = [
        project(
            "packages/beta",
            "beta",
            States::Roots(owned(&["packages/beta"])),
        ),
        project(
            "packages/alpha",
            "alpha",
            States::Roots(owned(&["packages/alpha/src"])),
        ),
        project(TOP, "mono", States::Nothing),
    ];

    let found = roots(&files, &[], &projects);

    assert_eq!(
        found,
        Ok(vec![
            inferred(&[TOP]).remove(0),
            stated("packages/alpha/src", "packages/alpha"),
            stated("packages/beta", "packages/beta"),
        ])
    );
}

/// A project's inferred roots are its folder `src` where a file of its own stands under it, then its folder of its own name where that folder is no package, then its own folder.
///
/// Scenario: the members are seven codebases, each with the roots that 1.18 of the graph page infers: a project `shop` with `src/shop/__init__.py` and a test; one with `shop/__init__.py` at its top; one with `shop/shop/__init__.py`; one with both `src/a.py` and `shop/lib/b.py`; a tree with no project and the file `a.py`; a project `alpha` at `packages/alpha` that holds `src/alpha/x.py`, under a top with no file of its own; and a project `app` whose folder `src` is itself a project, `lib`, which holds `lib/x.py`.
///
/// Expected behavior:
/// - the first infers `src` and then its folder; the second its folder alone, `shop` being a package; the third `shop` and then its folder; the fourth `src`, `shop` and its folder;
/// - the tree with no project infers its top;
/// - the sixth infers the top, and then `packages/alpha/src` and `packages/alpha`;
/// - the last infers the top, then `app` alone for `app`, no file of its own standing under its `src`, and then `app/src/lib` and `app/src` for the project inside.
#[test]
fn a_project_s_inferred_roots_are_its_src_then_its_folder_of_its_name_then_its_own_folder() {
    let shop = [project(TOP, "shop", States::Nothing)];
    let alpha = [project("packages/alpha", "alpha", States::Nothing)];
    let nested = [
        project("app", "app", States::Nothing),
        project("app/src", "lib", States::Nothing),
    ];
    let members: [(&[&str], &[Project], &[&str]); 7] = [
        (
            &["src/shop/__init__.py", "tests/test_shop.py"],
            &shop,
            &["src", TOP],
        ),
        (&["shop/__init__.py", "tests/test_shop.py"], &shop, &[TOP]),
        (&["shop/shop/__init__.py"], &shop, &["shop", TOP]),
        (&["shop/lib/b.py", "src/a.py"], &shop, &["src", "shop", TOP]),
        (&["a.py"], &[], &[TOP]),
        (
            &["packages/alpha/src/alpha/x.py"],
            &alpha,
            &[TOP, "packages/alpha/src", "packages/alpha"],
        ),
        (
            &["app/src/lib/x.py"],
            &nested,
            &[TOP, "app", "app/src/lib", "app/src"],
        ),
    ];

    let found = members.map(|(files, projects, _)| roots(&owned(files), &[], projects));

    for ((files, _, expected), found) in members.iter().zip(found) {
        assert_eq!(found, Ok(inferred(expected)), "{files:?}");
    }
}

/// A root that is given or stated and holds no file of the codebase, and a project whose roots cannot be read, each leave the codebase with no roots, named with its source, and nothing is inferred in their place.
///
/// Scenario: the codebase holds `src/shop/__init__.py`. Its roots are asked three times: with `srcc` given after `src`; with a project at the top that states the roots `src` and `lib`; and with a project at the top whose roots cannot be read.
///
/// Expected behavior:
/// - the first has no roots, by the given root `srcc`;
/// - the second has none, by the root `lib` that the project at the top states;
/// - the third has none, by the project at the top, which cannot be read.
#[test]
fn a_root_that_names_nothing_and_a_project_that_cannot_be_read_leave_no_roots() {
    let files = owned(&["src/shop/__init__.py"]);
    let at_the_top = |states| [project(TOP, "shop", states)];

    let given = roots(&files, &owned(&["src", "srcc"]), &[]);
    let stated = roots(
        &files,
        &[],
        &at_the_top(States::Roots(owned(&["src", "lib"]))),
    );
    let unread = roots(&files, &[], &at_the_top(States::Unread));

    assert_eq!(given, Err(Unfound::Given("srcc".to_owned())));
    assert_eq!(
        stated,
        Err(Unfound::Stated {
            project: TOP.to_owned(),
            root: "lib".to_owned()
        })
    );
    assert_eq!(unread, Err(Unfound::Unread(TOP.to_owned())));
}
