// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots (1.23 to 1.31): the layouts that a build of a project in place puts on Python's path, as measured on the backends' versions that section 5 names, each held as the reading and as the roots found from it. This file holds setuptools and hatchling; `stated/others.rs` the four other backends, and a folder read from a project's folder; `stated/forms.rs` each form that is not read; `stated/unread.rs` each file that cannot be read.

use std::collections::BTreeMap;
use std::path::Path;

use super::super::{Project, Reading, TOP, Unfound, Value, roots, stated};

mod forms;
mod others;
mod unread;

/// Returns `text` as a value of a file.
fn text(text: &str) -> Value {
    Value::Text(text.to_owned())
}

/// Returns the list of `texts` as a value of a file.
fn list(texts: &[&str]) -> Value {
    Value::List(texts.iter().map(|each| text(each)).collect())
}

/// Returns the table of `pairs` as a value of a file.
fn table(pairs: Vec<(&str, Value)>) -> Value {
    Value::Table(
        pairs
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

/// Puts `value` at `keys` of `fields`, making the tables on the way.
fn put(fields: &mut BTreeMap<String, Value>, keys: &[&str], value: Value) {
    let Some((first, rest)) = keys.split_first() else {
        return;
    };
    if rest.is_empty() {
        fields.insert((*first).to_owned(), value);
        return;
    }
    let inner = fields
        .entry((*first).to_owned())
        .or_insert_with(|| Value::Table(BTreeMap::new()));
    if let Value::Table(inner) = inner {
        put(inner, rest, value);
    }
}

/// A key's path from a file's top, and its value.
type Keyed<'k> = (&'k [&'k str], Value);

/// Returns the file of the project `demo-pkg`, built by `backend` or by none, with each of `keyed` put in it, in its order.
fn file(backend: Option<&str>, keyed: Vec<Keyed<'_>>) -> Value {
    let mut fields = BTreeMap::new();
    put(&mut fields, &["project", "name"], text("demo-pkg"));
    if let Some(backend) = backend {
        put(
            &mut fields,
            &["build-system", "build-backend"],
            text(backend),
        );
    }
    for (keys, value) in keyed {
        put(&mut fields, keys, value);
    }
    Value::Table(fields)
}

/// What a case gives: the reading of the project's file, and the roots found from it, or why there are none.
type Held = (Reading, Result<Vec<String>, Unfound>);

/// Returns what a tree whose top is the one project gives, with `file` as its `pyproject.toml` and `files` beside it.
fn held(file: &Value, files: &[&str]) -> Held {
    let mut paths: Vec<String> = files.iter().map(|path| (*path).to_owned()).collect();
    paths.push("pyproject.toml".to_owned());
    let reading = stated(TOP, Some(file), &paths);
    let codebase: Vec<String> = paths
        .iter()
        .filter(|path| {
            Path::new(path)
                .extension()
                .is_some_and(|ending| ending == "py")
        })
        .cloned()
        .collect();
    let project = Project {
        folder: TOP.to_owned(),
        states: reading.states(),
    };
    let found = roots(&codebase, &[], &[project])
        .map(|found| found.into_iter().map(|root| root.folder).collect());
    (reading, found)
}

/// Returns what each of `cases`, a file with the files beside it, gives.
fn each_held(cases: &[(Value, &[&str])]) -> Vec<Held> {
    cases
        .iter()
        .map(|(file, files)| held(file, files))
        .collect()
}

/// Returns `folders` as the roots that a reading finds.
fn found(folders: &[&str]) -> Vec<String> {
    folders.iter().map(|folder| (*folder).to_owned()).collect()
}

/// Returns what a file that states `folders` gives: the reading, and those folders as the roots.
fn states(folders: &[&str]) -> Held {
    (Reading::Roots(found(folders)), Ok(found(folders)))
}

/// Returns what a file that states nothing gives: the reading, and `inferred` as the root.
fn nothing(inferred: &str) -> Held {
    (Reading::Nothing, Ok(found(&[inferred])))
}

/// The package `demo_pkg` under `src`.
const SRC: &[&str] = &["src/demo_pkg/__init__.py"];
/// The package `demo_pkg` in the project's folder.
const FLAT: &[&str] = &["demo_pkg/__init__.py"];
/// The package `demo_pkg` under `lib`.
const LIB: &[&str] = &["lib/demo_pkg/__init__.py"];
/// Three packages, under `b`, `c` and `a`.
const THREE: &[&str] = &[
    "b/demo_pkg/__init__.py",
    "c/two/__init__.py",
    "a/one/__init__.py",
];

/// setuptools' folders by package name.
const PACKAGE_DIR: &[&str] = &["tool", "setuptools", "package-dir"];
/// setuptools' list or table of packages.
const PACKAGES: &[&str] = &["tool", "setuptools", "packages"];
/// The folders where setuptools finds packages.
const WHERE: &[&str] = &["tool", "setuptools", "packages", "find", "where"];
/// setuptools' modules.
const MODULES: &[&str] = &["tool", "setuptools", "py-modules"];

/// Returns setuptools' `package-dir` that gives the empty name `lib`.
fn lib_dir() -> Value {
    table(vec![("", text("lib"))])
}

/// Returns the file of a project of `setuptools.build_meta` with each of `keyed`.
fn st(keyed: Vec<Keyed<'_>>) -> Value {
    file(Some("setuptools.build_meta"), keyed)
}

/// A project of setuptools, or of no backend, is rooted where a build of it in place finds its packages, `find` before `package-dir`.
///
/// Scenario: projects at the tree's top, as setuptools 84.2.1 builds each in place: of `setuptools.build_meta`, no key, the package under `src` and in the folder; `package-dir` giving the empty name `lib`; `where` of `src`; `where` of `b`, `c` and `a`; a `find` with no `where`, the package under `src`; `packages` listing the package; `py-modules` listing a module; `package-dir` of `lib` beside `where` of `src`, the package under `src` and another under `lib`; `package-dir` of `lib` beside `packages`, and beside `py-modules`; of no backend, no key, and `package-dir` of `lib`; and of `setuptools.build_meta:__legacy__`, `package-dir` of `lib`.
///
/// Expected behavior:
/// - the files with no key state nothing, and are rooted at `src` and at the top;
/// - `package-dir` states `lib`; `where` states `src`, and `b`, `c` and `a` in the order written; a `find` with no `where` states the top;
/// - `packages` and `py-modules` state the top;
/// - beside `package-dir`, `where` states `src`, and `packages` and `py-modules` state `lib`;
/// - with no backend, nothing and `lib`; with the legacy backend, `lib`.
#[test]
fn a_project_of_setuptools_is_rooted_where_its_build_finds_its_packages() {
    let find = table(vec![("find", table(Vec::new()))]);
    let cases: [(Value, &[&str]); 14] = [
        (st(Vec::new()), SRC),
        (st(Vec::new()), FLAT),
        (st(vec![(PACKAGE_DIR, lib_dir())]), LIB),
        (st(vec![(WHERE, list(&["src"]))]), SRC),
        (st(vec![(WHERE, list(&["b", "c", "a"]))]), THREE),
        (st(vec![(PACKAGES, find)]), SRC),
        (st(vec![(PACKAGES, list(&["demo_pkg"]))]), FLAT),
        (st(vec![(MODULES, list(&["demo_mod"]))]), &["demo_mod.py"]),
        (
            st(vec![(PACKAGE_DIR, lib_dir()), (WHERE, list(&["src"]))]),
            &["src/demo_pkg/__init__.py", "lib/other/__init__.py"],
        ),
        (
            st(vec![
                (PACKAGE_DIR, lib_dir()),
                (PACKAGES, list(&["demo_pkg"])),
            ]),
            LIB,
        ),
        (
            st(vec![
                (PACKAGE_DIR, lib_dir()),
                (MODULES, list(&["demo_mod"])),
            ]),
            &["lib/demo_mod.py"],
        ),
        (file(None, Vec::new()), SRC),
        (file(None, vec![(PACKAGE_DIR, lib_dir())]), LIB),
        (
            file(
                Some("setuptools.build_meta:__legacy__"),
                vec![(PACKAGE_DIR, lib_dir())],
            ),
            LIB,
        ),
    ];

    let got = each_held(&cases);

    assert_eq!(got[0..2], [nothing("src"), nothing(TOP)]);
    assert_eq!(
        got[2..6],
        [
            states(&["lib"]),
            states(&["src"]),
            states(&["b", "c", "a"]),
            states(&[TOP]),
        ]
    );
    assert_eq!(got[6..8], [states(&[TOP]), states(&[TOP])]);
    assert_eq!(
        got[8..11],
        [states(&["src"]), states(&["lib"]), states(&["lib"])]
    );
    assert_eq!(
        got[11..14],
        [nothing("src"), states(&["lib"]), states(&["lib"])]
    );
}

/// hatchling's wheel's packages.
const WHEEL: &[&str] = &["tool", "hatch", "build", "targets", "wheel", "packages"];
/// hatchling's build-level packages.
const BUILD_PACKAGES: &[&str] = &["tool", "hatch", "build", "packages"];
/// hatchling's folders for a build in place.
const DEV_DIRS: &[&str] = &["tool", "hatch", "build", "dev-mode-dirs"];
/// hatchling's files forced into the wheel.
const FORCE_INCLUDE: &[&str] = &[
    "tool",
    "hatch",
    "build",
    "targets",
    "wheel",
    "force-include",
];

/// flit-core's module's name.
const MODULE: &[&str] = &["tool", "flit", "module", "name"];
/// `uv_build`'s folder of modules.
const MODULE_ROOT: &[&str] = &["tool", "uv", "build-backend", "module-root"];
/// poetry-core's packages.
const POETRY_PACKAGES: &[&str] = &["tool", "poetry", "packages"];
/// pdm-backend's folder of packages.
const PDM_DIR: &[&str] = &["tool", "pdm", "build", "package-dir"];

/// Returns the file of a project of hatchling with each of `keyed`.
fn hatch(keyed: Vec<Keyed<'_>>) -> Value {
    file(Some("hatchling.build"), keyed)
}

/// Returns the file of a project of hatchling whose wheel's `packages` are `names`.
fn wheel(names: &[&str]) -> Value {
    hatch(vec![(WHEEL, list(names))])
}

/// A project of hatchling is rooted where a build of it in place puts the folder above each package that holds a Python file, the packages taken in the order of their paths.
///
/// Scenario: projects of `hatchling.build` at the tree's top, as hatchling 1.33.0 builds each in place: no key, the package under `src` and in the folder; the wheel's `packages` naming `lib/demo_pkg`; `src`, itself the package; `b/demo_pkg`, `c/two` and `a/one`; `src/core` and `src-extra/plugin`; `lib/demo_pkg` and `data/assets`, which holds a JSON file alone; `lib/demo_pkg` and `src/demo`, beside which `src/demo_extra` stands; `src/demo_pkg/.`; `src/demo_pkg/..`; the module file `lib/demo_mod.py`; `a/b/pkg`, of three parts; an empty list, the package under `src`; and `src/demo_pkg` with a `force-include`.
///
/// Expected behavior:
/// - the files with no key state nothing, and are rooted at `src` and at the top;
/// - the wheel's packages state `lib`; the top; `a`, `b` and `c`; `src-extra` and then `src`; `lib` alone; `lib` alone; `src`; the top; `lib`; `a/b`; the top for the empty list; and `src` beside the `force-include`.
#[test]
fn a_project_of_hatchling_is_rooted_above_its_packages() {
    let forced = hatch(vec![
        (WHEEL, list(&["src/demo_pkg"])),
        (
            FORCE_INCLUDE,
            table(vec![("extra/tool.py", text("demo_pkg/tool.py"))]),
        ),
    ]);
    let cases: [(Value, &[&str]); 14] = [
        (hatch(Vec::new()), SRC),
        (hatch(Vec::new()), FLAT),
        (wheel(&["lib/demo_pkg"]), LIB),
        (
            wheel(&["src"]),
            &["src/__init__.py", "src/contexts/__init__.py"],
        ),
        (wheel(&["b/demo_pkg", "c/two", "a/one"]), THREE),
        (
            wheel(&["src/core", "src-extra/plugin"]),
            &["src/core/__init__.py", "src-extra/plugin/__init__.py"],
        ),
        (
            wheel(&["lib/demo_pkg", "data/assets"]),
            &["lib/demo_pkg/__init__.py", "data/assets/x.json"],
        ),
        (
            wheel(&["lib/demo_pkg", "src/demo"]),
            &["lib/demo_pkg/__init__.py", "src/demo_extra/__init__.py"],
        ),
        (wheel(&["src/demo_pkg/."]), SRC),
        (wheel(&["src/demo_pkg/.."]), SRC),
        (wheel(&["lib/demo_mod.py"]), &["lib/demo_mod.py"]),
        (wheel(&["a/b/pkg"]), &["a/b/pkg/__init__.py"]),
        (wheel(&[]), SRC),
        (forced, &["src/demo_pkg/__init__.py", "extra/tool.py"]),
    ];

    let got = each_held(&cases);

    assert_eq!(got[0..2], [nothing("src"), nothing(TOP)]);
    assert_eq!(
        got[2..5],
        [states(&["lib"]), states(&[TOP]), states(&["a", "b", "c"])]
    );
    assert_eq!(
        got[5..8],
        [
            states(&["src-extra", "src"]),
            states(&["lib"]),
            states(&["lib"]),
        ]
    );
    assert_eq!(
        got[8..12],
        [
            states(&["src"]),
            states(&[TOP]),
            states(&["lib"]),
            states(&["a/b"]),
        ]
    );
    assert_eq!(got[12..14], [states(&[TOP]), states(&["src"])]);
}

/// A project of hatchling is rooted at its `dev-mode-dirs` where it gives them, in the order of their paths, and else above its build-level `packages` where the wheel's target names none.
///
/// Scenario: projects of `hatchling.build` at the tree's top, as hatchling 1.33.0 builds each in place: `dev-mode-dirs` of `b`, `c` and `a`; of `.` and `-x`; of `b`, `c` and `a` beside the wheel's `packages` naming `b/demo_pkg`; of `lib` beside the wheel's `packages` naming `data/assets`, which holds a JSON file alone; the build-level `packages` naming `lib/demo_pkg`; and both, the wheel's naming `src/demo_pkg`, a package under each.
///
/// Expected behavior:
/// - `dev-mode-dirs` state `a`, `b` and `c`; the top and then `-x`; `a`, `b` and `c`; and `lib`, whatever the wheel's `packages` say;
/// - the build-level `packages` state `lib`, and the wheel's win over them, `src`.
#[test]
fn a_project_of_hatchling_is_rooted_at_its_dev_mode_dirs_and_else_above_its_build_s_packages() {
    let cases: [(Value, &[&str]); 6] = [
        (hatch(vec![(DEV_DIRS, list(&["b", "c", "a"]))]), THREE),
        (
            hatch(vec![(DEV_DIRS, list(&[".", "-x"]))]),
            &["demo_pkg/__init__.py", "-x/y.py"],
        ),
        (
            hatch(vec![
                (DEV_DIRS, list(&["b", "c", "a"])),
                (WHEEL, list(&["b/demo_pkg"])),
            ]),
            THREE,
        ),
        (
            hatch(vec![
                (DEV_DIRS, list(&["lib"])),
                (WHEEL, list(&["data/assets"])),
            ]),
            &["lib/demo_pkg/__init__.py", "data/assets/x.json"],
        ),
        (hatch(vec![(BUILD_PACKAGES, list(&["lib/demo_pkg"]))]), LIB),
        (
            hatch(vec![
                (BUILD_PACKAGES, list(&["lib/demo_pkg"])),
                (WHEEL, list(&["src/demo_pkg"])),
            ]),
            &["lib/demo_pkg/__init__.py", "src/demo_pkg/__init__.py"],
        ),
    ];

    let got = each_held(&cases);

    assert_eq!(
        got[0..4],
        [
            states(&["a", "b", "c"]),
            states(&[TOP, "-x"]),
            states(&["a", "b", "c"]),
            states(&["lib"]),
        ]
    );
    assert_eq!(got[4..6], [states(&["lib"]), states(&["src"])]);
}
