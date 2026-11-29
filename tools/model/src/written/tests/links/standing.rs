// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what stands at a link's path, and of which of it the codebase's files are, against 1.12 to 1.14, 1.45 to 1.47, 1.50 to 1.52 and 1.56 of `docs/spec/graph.md`.

use super::{at_links, file, left, link, nested, standing};
use crate::graph::Kind;
use crate::written::{Codebase, Found, Left, NotThrough, held, kind, module_name, through};

/// A link to a file gives its path a file of that file's bytes, which is a file of the codebase by the link's own name.
///
/// Scenario: a tree holds `pkg/__init__.py`, `pkg/a.py`, `data.txt` and `helper.py`, and three links: `pkg/b.py` to `a.py`; `x.py` to `data.txt`; and `plain` to `helper.py`. Python loads `pkg.a` and `pkg.b` as two modules, the second from `pkg/a.py`, and `x` from `data.txt`, and finds no module `plain`.
///
/// Expected behavior:
/// - `pkg/b.py`, `x.py` and `plain` each stand as a file, with the path of the file whose bytes it holds;
/// - the codebase's files are the three that the tree lists with the ending `.py`, and `pkg/b.py` and `x.py`, and not `plain`, whose own name has no such ending;
/// - `pkg/b.py` and `x.py` are kept with `pkg/a.py` and `data.txt`, and nothing is left out.
#[test]
fn a_link_to_a_file_gives_its_path_a_file_that_is_the_codebase_s_by_the_link_s_own_name() {
    let tree = [
        file("pkg/__init__.py"),
        file("pkg/a.py"),
        file("data.txt"),
        file("helper.py"),
        link("pkg/b.py", "a.py"),
        link("x.py", "data.txt"),
        link("plain", "helper.py"),
    ];

    let (read, taken) = (through(&tree), held(&tree));

    let linked = [
        ("pkg/b.py", "pkg/a.py"),
        ("plain", "helper.py"),
        ("x.py", "data.txt"),
    ];
    assert_eq!(at_links(&read), standing(&linked));
    assert_eq!(
        taken.files,
        [
            "helper.py",
            "pkg/__init__.py",
            "pkg/a.py",
            "pkg/b.py",
            "x.py"
        ]
    );
    let kept = [
        ("pkg/b.py".to_owned(), b"pkg/a.py".to_vec()),
        ("x.py".to_owned(), b"data.txt".to_vec()),
    ];
    assert_eq!(
        (taken.at_links, taken.left_out),
        (kept.to_vec(), Vec::new())
    );
}

/// A link to a folder gives its path what stands under the folder: a file as a file and a nested tree as a nested tree.
///
/// Scenario: a tree holds `shared/lib/__init__.py`, `shared/lib/core.py`, `shared/lib/util.py`, a nested tree at `shared/lib/vendor`, `app/_shared/__init__.py`, and the link `app/_shared/lib` to `../../shared/lib`. Python loads `app._shared.lib.core` from `shared/lib/core.py`, a module apart from `shared.lib.core`, and reads its `from . import util` as `app._shared.lib.util`.
///
/// Expected behavior:
/// - under the link stand the three files, each at the same path from it and with the path of the file whose bytes it holds;
/// - a nested tree stands at `app/_shared/lib/vendor`, beside the one at `shared/lib/vendor`;
/// - the codebase's files are the seven, and the link is not left out: the two nested trees are.
#[test]
fn a_link_to_a_folder_gives_its_path_the_files_and_the_nested_trees_under_the_folder() {
    let tree = [
        file("shared/lib/__init__.py"),
        file("shared/lib/core.py"),
        file("shared/lib/util.py"),
        nested("shared/lib/vendor"),
        file("app/_shared/__init__.py"),
        link("app/_shared/lib", "../../shared/lib"),
    ];

    let (read, taken) = (through(&tree), held(&tree));

    assert_eq!(
        at_links(&read),
        standing(&[
            ("app/_shared/lib/__init__.py", "shared/lib/__init__.py"),
            ("app/_shared/lib/core.py", "shared/lib/core.py"),
            ("app/_shared/lib/util.py", "shared/lib/util.py"),
        ])
    );
    assert_eq!(
        read.nested,
        [
            b"app/_shared/lib/vendor".to_vec(),
            b"shared/lib/vendor".to_vec()
        ]
    );
    assert_eq!(taken.files.len(), 7);
    assert_eq!(
        taken.left_out,
        [
            (b"app/_shared/lib/vendor".to_vec(), Left::Nested),
            (b"shared/lib/vendor".to_vec(), Left::Nested),
        ]
    );
}

/// A file that stands at a link's path has the kind and the module name that this path gives.
///
/// Scenario: a tree holds `pkg/__init__.py`, `pkg/a.py`, `tests/__init__.py` and the link `tests/test_a.py` to `../pkg/a.py`; its files are read under the top as the one given root. Python loads `pkg.a` and `tests.test_a`, the second from `pkg/a.py`.
///
/// Expected behavior:
/// - `tests/test_a.py` is a file of the codebase, kept with `pkg/a.py`;
/// - it is a test file, where `pkg/a.py` is a source file;
/// - its module name is `tests.test_a`, and that of `pkg/a.py` is `pkg.a`.
#[test]
fn a_file_at_a_link_s_path_has_the_kind_and_the_module_name_of_that_path() {
    let tree = [
        file("pkg/__init__.py"),
        file("pkg/a.py"),
        file("tests/__init__.py"),
        link("tests/test_a.py", "../pkg/a.py"),
    ];

    let taken = held(&tree);

    assert_eq!(
        taken.at_links,
        [("tests/test_a.py".to_owned(), b"pkg/a.py".to_vec())]
    );
    assert_eq!(
        (kind("tests/test_a.py"), kind("pkg/a.py")),
        (Kind::Test, Kind::Source)
    );
    let codebase = Codebase {
        files: taken.files,
        found: Found::Given(vec![".".to_owned()]),
        imports: Vec::new(),
        binds: Vec::new(),
    };
    assert_eq!(
        module_name("tests/test_a.py", &codebase).as_deref(),
        Some("tests.test_a")
    );
    assert_eq!(module_name("pkg/a.py", &codebase).as_deref(), Some("pkg.a"));
}

/// A `pyproject.toml` that stands at a link's path makes no project.
///
/// Scenario: a tree holds `pyproject.toml`, `proj/pyproject.toml`, `proj/m.py`, the link `app/vendored` to `../proj`, and the link `tools/pyproject.toml` to `../proj/pyproject.toml`. The system resolves both `app/vendored/pyproject.toml` and `tools/pyproject.toml` to `proj/pyproject.toml`.
///
/// Expected behavior:
/// - a `pyproject.toml` stands at `app/vendored/pyproject.toml` and at `tools/pyproject.toml`, each with the path at which the tree lists the file, `proj/pyproject.toml`;
/// - the projects are the top and `proj`, and neither `app/vendored` nor `tools`.
#[test]
fn a_pyproject_toml_that_stands_at_a_link_s_path_makes_no_project() {
    let tree = [
        file("pyproject.toml"),
        file("proj/pyproject.toml"),
        file("proj/m.py"),
        link("app/vendored", "../proj"),
        link("tools/pyproject.toml", "../proj/pyproject.toml"),
    ];

    let read = through(&tree);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("app/vendored/m.py", "proj/m.py"),
            ("app/vendored/pyproject.toml", "proj/pyproject.toml"),
            ("tools/pyproject.toml", "proj/pyproject.toml"),
        ])
    );
    assert_eq!(read.projects(), [b".".to_vec(), b"proj".to_vec()]);
}

/// A link that is not read through is left out with why at each path at which it stands, and a file at a link's path whose path is no text is left out as any such file.
///
/// Scenario: a tree holds `pkg/kept.py`; the link `pkg/gone.py` to `absent.py`; the link `mirror` to `pkg`; a link whose name is the bytes `caf\xe9.py`, no UTF-8, to `pkg/kept.py`; and the link `far.py` to `/srv/far.py`. The entries are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - the codebase's files are `mirror/kept.py` and `pkg/kept.py`;
/// - left out are the file at the path that is no text, as such a file; `far.py`, as a link that leads outside; and the link to nothing, at `mirror/gone.py` and at `pkg/gone.py`;
/// - the tree is read whole, and the entries in the reverse order are read alike.
#[test]
fn a_link_not_read_through_is_left_out_with_why_at_each_path_at_which_it_stands() {
    let named = b"caf\xe9.py".to_vec();
    let mut tree = vec![
        file("pkg/kept.py"),
        link("pkg/gone.py", "absent.py"),
        link("mirror", "pkg"),
        crate::written::Entry {
            path: named.clone(),
            stands: crate::written::Stands::Link(b"pkg/kept.py".to_vec()),
        },
        link("far.py", "/srv/far.py"),
    ];

    let taken = held(&tree);
    tree.reverse();
    let otherwise = held(&tree);

    assert_eq!(taken.files, ["mirror/kept.py", "pkg/kept.py"]);
    let mut links = left(&[
        ("far.py", NotThrough::Outside),
        ("mirror/gone.py", NotThrough::Nothing),
        ("pkg/gone.py", NotThrough::Nothing),
    ]);
    let mut expected = vec![(named, Left::NotText)];
    expected.extend(links.drain(..).map(|(path, why)| (path, Left::Link(why))));
    expected.sort();
    assert_eq!(taken.left_out, expected);
    assert!(taken.whole);
    assert_eq!(taken, otherwise);
}
