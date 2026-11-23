// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states where this version does not read its form (1.31), where the file cannot be read (1.30), and a folder read from a project's folder (1.24).

use super::super::super::{Reading, TOP, Unfound, Value, stated};
use super::{FLAT, LIB, SRC, each_rooted, file, found, list, nested, rooted, table, text};

/// A file that states its layout in a form that this version does not read is not read, and its project's root is inferred.
///
/// Scenario: projects at the tree's top, each with its package in its folder: one of the backend `maturin`; one of setuptools with a `setup.py` beside its file, and one with a `setup.cfg`; one of setuptools whose `package-dir` gives `demo_pkg` the folder `code/inner`; one of hatchling whose wheel's `sources` are given, and one whose `only-include` is; two of flit-core, whose module `nowhere` stands in no folder, and whose module `demo_pkg` stands both under `src` and in its folder; and one of setuptools whose `where` is empty, its package under `src`.
///
/// Expected behavior:
/// - each of the nine is read as not read;
/// - the roots of the first seven are the top, inferred, and those of the last two `src`, inferred.
#[test]
fn a_form_that_this_version_does_not_read_leaves_the_root_inferred() {
    let wheel = |key: &str, value: Value| {
        file(
            Some("hatchling.build"),
            Some(nested(&["hatch", "build", "targets", "wheel", key], value)),
        )
    };
    let flit = |name: &str| {
        file(
            Some("flit_core.buildapi"),
            Some(nested(&["flit", "module", "name"], text(name))),
        )
    };
    let cases: [(Value, &[&str]); 9] = [
        (file(Some("maturin"), None), FLAT),
        (
            file(Some("setuptools.build_meta"), None),
            &["demo_pkg/__init__.py", "setup.py"],
        ),
        (
            file(Some("setuptools.build_meta"), None),
            &["demo_pkg/__init__.py", "setup.cfg"],
        ),
        (
            file(
                Some("setuptools.build_meta"),
                Some(nested(
                    &["setuptools", "package-dir"],
                    table(vec![("demo_pkg", text("code/inner"))]),
                )),
            ),
            &["code/inner/__init__.py"],
        ),
        (wheel("sources", table(vec![("lib", text(""))])), LIB),
        (wheel("only-include", list(&["lib/demo_pkg"])), LIB),
        (flit("nowhere"), FLAT),
        (
            flit("demo_pkg"),
            &["demo_pkg/__init__.py", "src/demo_pkg/__init__.py"],
        ),
        (
            file(
                Some("setuptools.build_meta"),
                Some(nested(
                    &["setuptools", "packages", "find", "where"],
                    list(&[]),
                )),
            ),
            SRC,
        ),
    ];

    let readings: Vec<Reading> = cases
        .iter()
        .map(|(file, files)| {
            let paths: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
            stated(TOP, Some(file), &paths)
        })
        .collect();
    assert_eq!(readings, vec![Reading::NotRead; 9]);
    let mut inferred = vec![Ok(found(&[TOP])); 7];
    inferred.extend([Ok(found(&["src"])), Ok(found(&["src"]))]);
    assert_eq!(each_rooted(&cases), inferred);
}

/// A file that cannot be read leaves its project's roots unknown, and the codebase unread.
///
/// Scenario: projects at the tree's top, each with its package in its folder, whose file is no TOML; names a backend by a value that is no text; is of hatchling and names its `packages` by a text; of `uv_build` and names its `module-root` by a list; of poetry-core and lists a `packages` item that is no table; of setuptools and gives its `package-dir` a list; of `uv_build` and names the `module-root` `../x`, above the top, and `/x`, from the system's root; and of flit-core and names the module `a..b`.
///
/// Expected behavior:
/// - each of the nine is read as unread;
/// - the codebase of each has no roots, for the top's project, whose roots cannot be read.
#[test]
fn a_file_that_cannot_be_read_leaves_the_roots_unknown() {
    let stating =
        |backend: &str, keys: &[&str], value: Value| file(Some(backend), Some(nested(keys, value)));
    let module_root = |root: &str| {
        stating(
            "uv_build",
            &["uv", "build-backend", "module-root"],
            text(root),
        )
    };
    let files = vec![
        Value::Other,
        file(None, None),
        stating(
            "hatchling.build",
            &["hatch", "build", "targets", "wheel", "packages"],
            text("src"),
        ),
        stating(
            "uv_build",
            &["uv", "build-backend", "module-root"],
            list(&["src"]),
        ),
        stating(
            "poetry.core.masonry.api",
            &["poetry", "packages"],
            list(&["demo_pkg"]),
        ),
        stating(
            "setuptools.build_meta",
            &["setuptools", "package-dir"],
            list(&["lib"]),
        ),
        module_root("../x"),
        module_root("/x"),
        stating(
            "flit_core.buildapi",
            &["flit", "module", "name"],
            text("a..b"),
        ),
    ];
    let mut files = files;
    if let Value::Table(fields) = &mut files[1] {
        fields.insert(
            "build-system".to_owned(),
            table(vec![("build-backend", Value::Other)]),
        );
    }
    let paths = vec![
        "demo_pkg/__init__.py".to_owned(),
        "pyproject.toml".to_owned(),
    ];

    let readings: Vec<Reading> = files
        .iter()
        .enumerate()
        .map(|(at, file)| stated(TOP, (at > 0).then_some(file), &paths))
        .collect();
    let roots: Vec<_> = files
        .iter()
        .skip(1)
        .map(|file| rooted(file, FLAT))
        .collect();

    assert_eq!(readings, vec![Reading::Unread; 9]);
    assert_eq!(roots, vec![Err(Unfound::Unread(TOP.to_owned())); 8]);
}

/// A folder that a key names is read from the project's folder.
///
/// Scenario: a project at `p`, of `uv_build`, names its `module-root` as `./src/`, `src/.`, `.`, the empty text and `../shared`; the tree holds `p/pyproject.toml` alone.
///
/// Expected behavior:
/// - the first two state `p/src`, the next two `p`, and the last `shared`, the folder beside `p`.
#[test]
fn a_folder_that_a_key_names_is_read_from_the_project_s_folder() {
    let paths = vec!["p/pyproject.toml".to_owned()];
    let module_root = |root: &str| {
        let file = file(
            Some("uv_build"),
            Some(nested(&["uv", "build-backend", "module-root"], text(root))),
        );
        stated("p", Some(&file), &paths)
    };

    let readings: Vec<Reading> = ["./src/", "src/.", ".", "", "../shared"]
        .into_iter()
        .map(module_root)
        .collect();

    let stating = |folder: &str| Reading::Roots(vec![folder.to_owned()]);
    assert_eq!(
        readings,
        [
            stating("p/src"),
            stating("p/src"),
            stating("p"),
            stating("p"),
            stating("shared"),
        ]
    );
}
