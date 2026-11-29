// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of what stands at a link's path, and of the links that are
//! left out, against 1.45 to 1.47, 1.51, 1.52 and 1.56 of
//! `docs/spec/graph.md`.

use super::super::given::path;
use super::{at_links, file, left, link, nested, standing};
use crate::tree::{Entry, NotThrough, Standing, Stands, TreePath, read_through};

/// A link to a file gives its path a file of that file's bytes, whatever the link is named.
///
/// Scenario: the entries are `pkg/a.py`, `data.txt` and `helper.py`, and three links: `pkg/b.py` to `a.py`; `x.py` to `data.txt`; and `plain` to `helper.py`. Python loads `pkg.a` and `pkg.b` of such a tree as two modules, the second from `pkg/a.py`, and `x` from `data.txt`.
///
/// Expected behavior:
/// - the files are the three that the tree lists, each with its own path, and the three links' paths, each with the path of the file whose bytes it holds;
/// - no link is left out, no nested tree stands, and the tree is read whole.
#[test]
fn a_link_to_a_file_gives_its_path_a_file_of_that_file_s_bytes() {
    let entries = [
        file("pkg/a.py"),
        file("data.txt"),
        file("helper.py"),
        link("pkg/b.py", "a.py"),
        link("x.py", "data.txt"),
        link("plain", "helper.py"),
    ];

    let read = read_through(&entries);

    assert_eq!(
        read.files,
        standing(&[
            ("data.txt", "data.txt"),
            ("helper.py", "helper.py"),
            ("pkg/a.py", "pkg/a.py"),
            ("pkg/b.py", "pkg/a.py"),
            ("plain", "helper.py"),
            ("x.py", "data.txt"),
        ])
    );
    assert_eq!(
        (read.left_out, read.nested, read.whole),
        (Vec::new(), Vec::new(), true)
    );
}

/// A link to a folder gives its path what stands under the folder: a file as a file and a nested tree as a nested tree.
///
/// Scenario: the entries are `shared/lib/__init__.py`, `shared/lib/core.py`, a nested tree at `shared/lib/vendor`, `app/_shared/__init__.py`, and the link `app/_shared/lib` to `../../shared/lib`. Python loads `app._shared.lib.core` of such a tree from `shared/lib/core.py`, a module apart from `shared.lib.core`.
///
/// Expected behavior:
/// - under the link stand the two files, each at the same path from it and with the path of the file whose bytes it holds;
/// - a nested tree stands at `app/_shared/lib/vendor`, beside the one at `shared/lib/vendor`;
/// - the link is not left out.
#[test]
fn a_link_to_a_folder_gives_its_path_the_files_and_the_nested_trees_under_the_folder() {
    let entries = [
        file("shared/lib/__init__.py"),
        file("shared/lib/core.py"),
        nested("shared/lib/vendor"),
        file("app/_shared/__init__.py"),
        link("app/_shared/lib", "../../shared/lib"),
    ];

    let read = read_through(&entries);

    assert_eq!(
        at_links(&read),
        standing(&[
            ("app/_shared/lib/__init__.py", "shared/lib/__init__.py"),
            ("app/_shared/lib/core.py", "shared/lib/core.py"),
        ])
    );
    assert_eq!(
        read.nested,
        [path("app/_shared/lib/vendor"), path("shared/lib/vendor")]
    );
    assert_eq!(read.left_out, Vec::new());
}

/// A `pyproject.toml` that stands only at a link's path is given with the path at which the tree lists the file.
///
/// Scenario: the entries are `pyproject.toml`, `proj/pyproject.toml`, `proj/m.py`, the link `app/vendored` to `../proj`, and the link `tools/pyproject.toml` to `../proj/pyproject.toml`. On a disk, the system resolves `app/vendored/pyproject.toml` and `tools/pyproject.toml` of such a tree to `proj/pyproject.toml`.
///
/// Expected behavior:
/// - the files named `pyproject.toml` whose two paths differ are those at `app/vendored/pyproject.toml` and at `tools/pyproject.toml`, each with `proj/pyproject.toml`;
/// - the two that the tree lists itself, at the top and in `proj`, each stand with their own path.
#[test]
fn a_pyproject_toml_that_stands_only_at_a_link_s_path_is_given_with_where_the_tree_lists_it() {
    let entries = [
        file("pyproject.toml"),
        file("proj/pyproject.toml"),
        file("proj/m.py"),
        link("app/vendored", "../proj"),
        link("tools/pyproject.toml", "../proj/pyproject.toml"),
    ];

    let read = read_through(&entries);

    let named = |file: &&Standing| file.path.as_bytes().ends_with(b"pyproject.toml");
    let (linked, listed): (Vec<&Standing>, Vec<&Standing>) = read
        .files
        .iter()
        .filter(named)
        .partition(|file| file.path != file.bytes_of);
    let of = |files: Vec<&Standing>| files.into_iter().cloned().collect::<Vec<Standing>>();
    assert_eq!(
        of(linked),
        standing(&[
            ("app/vendored/pyproject.toml", "proj/pyproject.toml"),
            ("tools/pyproject.toml", "proj/pyproject.toml"),
        ])
    );
    assert_eq!(
        of(listed),
        standing(&[
            ("proj/pyproject.toml", "proj/pyproject.toml"),
            ("pyproject.toml", "pyproject.toml"),
        ])
    );
}

/// A link that is not read through is left out with why at each path at which it stands, in whatever order the entries are given.
///
/// Scenario: the entries are `pkg/kept.py`; the link `pkg/gone.py` to `absent.py`; the link `mirror` to `pkg`; a link whose name is the bytes `caf\xe9.py`, no UTF-8, to `pkg/kept.py`; and the link `far.py` to `/srv/far.py`. They are read as given, and again in the reverse order.
///
/// Expected behavior:
/// - at the path that is no text stands a file with the bytes of `pkg/kept.py`, and under `mirror` what stands under `pkg`;
/// - `far.py` is left out as leading outside, and the link to nothing at `mirror/gone.py` and at `pkg/gone.py`;
/// - the entries in the reverse order are read alike.
#[test]
fn a_link_not_read_through_is_left_out_with_why_at_each_path_at_which_it_stands() {
    let named = TreePath::new(b"caf\xe9.py".to_vec()).expect("the bytes name a place");
    let mut entries = vec![
        file("pkg/kept.py"),
        link("pkg/gone.py", "absent.py"),
        link("mirror", "pkg"),
        Entry {
            path: named.clone(),
            stands: Stands::Link(b"pkg/kept.py".to_vec()),
        },
        link("far.py", "/srv/far.py"),
    ];

    let read = read_through(&entries);
    entries.reverse();
    let otherwise = read_through(&entries);

    let mut linked = vec![Standing {
        path: named,
        bytes_of: path("pkg/kept.py"),
    }];
    linked.extend(standing(&[("mirror/kept.py", "pkg/kept.py")]));
    assert_eq!(at_links(&read), linked);
    assert_eq!(
        read.left_out,
        left(&[
            ("far.py", NotThrough::Outside),
            ("mirror/gone.py", NotThrough::Nothing),
            ("pkg/gone.py", NotThrough::Nothing),
        ])
    );
    assert_eq!(read, otherwise);
}
