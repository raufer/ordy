// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states of its roots (1.23 to 1.31): for each build backend, the layouts that a build of the project in place puts on Python's path, as measured on the backend's version that section 5 names; `stated/forms.rs`, each form that is not read or cannot be read, and a folder read from a project's folder.

use std::path::Path;

use super::super::{Project, Reading, TOP, Unfound, Value, roots, stated};

mod forms;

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

/// Returns the value at `keys`, one table a level down, that holds `value` at the last.
fn nested(keys: &[&str], value: Value) -> Value {
    keys.iter()
        .rev()
        .fold(value, |inner, key| table(vec![(key, inner)]))
}

/// Returns the file of the project `demo-pkg`, built by `backend` or by none, with `tool` as its table `tool` where it is given.
fn file(backend: Option<&str>, tool: Option<Value>) -> Value {
    let mut pairs = vec![(
        "project",
        table(vec![("name", text("demo-pkg")), ("version", text("0.1.0"))]),
    )];
    if let Some(backend) = backend {
        pairs.push((
            "build-system",
            table(vec![
                ("requires", list(&["a-backend"])),
                ("build-backend", text(backend)),
            ]),
        ));
    }
    if let Some(tool) = tool {
        pairs.push(("tool", tool));
    }
    table(pairs)
}

/// Returns the roots of a tree whose top is the one project, with `file` as its `pyproject.toml` and `files` beside it: the folders found, or why there are none.
fn rooted(file: &Value, files: &[&str]) -> Result<Vec<String>, Unfound> {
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
    roots(&codebase, &[], &[project])
        .map(|found| found.into_iter().map(|root| root.folder).collect())
}

/// Returns the roots of each of `cases`, a file with the files beside it.
fn each_rooted(cases: &[(Value, &[&str])]) -> Vec<Result<Vec<String>, Unfound>> {
    cases
        .iter()
        .map(|(file, files)| rooted(file, files))
        .collect()
}

/// Returns `folders` as the roots that a reading finds.
fn found(folders: &[&str]) -> Vec<String> {
    folders.iter().map(|folder| (*folder).to_owned()).collect()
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

/// A project of setuptools, or of no backend, is rooted where a build of it in place finds its packages.
///
/// Scenario: projects of setuptools' backend, at the tree's top: one that states no key, its package under `src`; one that states none, its package in its folder; one whose `package-dir` gives the empty name `lib`, its package there; one whose `packages.find.where` is `src`; one whose `where` is `b`, `c` and `a`, a package in each; one that lists `packages`; one that lists `py-modules`, its module in its folder; and two projects that name no backend: one that states no key, its package under `src`, and one whose `package-dir` gives the empty name `lib`. As setuptools 84.2.1 builds each in place, it puts `src`, `lib` or `src` on the path, or maps each package to the folder that holds it.
///
/// Expected behavior:
/// - the roots are `src`; the top; `lib`; `src`; `b`, `c` and `a`, in the order written; the top; the top; `src`; and `lib`.
#[test]
fn a_project_of_setuptools_is_rooted_where_its_build_finds_its_packages() {
    let setuptools = |tool: Option<Value>| file(Some("setuptools.build_meta"), tool);
    let cases: [(Value, &[&str]); 9] = [
        (setuptools(None), SRC),
        (setuptools(None), FLAT),
        (
            setuptools(Some(nested(
                &["setuptools", "package-dir"],
                table(vec![("", text("lib"))]),
            ))),
            LIB,
        ),
        (
            setuptools(Some(nested(
                &["setuptools", "packages", "find", "where"],
                list(&["src"]),
            ))),
            SRC,
        ),
        (
            setuptools(Some(nested(
                &["setuptools", "packages", "find", "where"],
                list(&["b", "c", "a"]),
            ))),
            THREE,
        ),
        (
            setuptools(Some(nested(
                &["setuptools", "packages"],
                list(&["demo_pkg"]),
            ))),
            FLAT,
        ),
        (
            setuptools(Some(nested(
                &["setuptools", "py-modules"],
                list(&["demo_mod"]),
            ))),
            &["demo_mod.py"],
        ),
        (file(None, None), SRC),
        (
            file(
                None,
                Some(nested(
                    &["setuptools", "package-dir"],
                    table(vec![("", text("lib"))]),
                )),
            ),
            LIB,
        ),
    ];

    assert_eq!(
        each_rooted(&cases),
        [
            Ok(found(&["src"])),
            Ok(found(&[TOP])),
            Ok(found(&["lib"])),
            Ok(found(&["src"])),
            Ok(found(&["b", "c", "a"])),
            Ok(found(&[TOP])),
            Ok(found(&[TOP])),
            Ok(found(&["src"])),
            Ok(found(&["lib"])),
        ]
    );
}

/// A project of hatchling is rooted where a build of it in place puts its folders, in the order of their paths.
///
/// Scenario: projects of `hatchling.build` at the tree's top: one that states no key, its package under `src`; one that states none, its package in its folder; one whose `packages` names `lib/demo_pkg`; one whose `packages` names `src`, the package itself; one whose `packages` names `b/demo_pkg`, `c/two` and `a/one`; one whose `dev-mode-dirs` are `b`, `c` and `a`; one whose `packages` is empty, its package under `src`; and one whose `packages` names `src/demo_pkg` and whose `force-include` adds a file to the package. As hatchling 1.33.0 builds each in place, it puts these folders on the path, in the order of their paths.
///
/// Expected behavior:
/// - the roots are `src`; the top; `lib`; the top; `a`, `b` and `c`; `a`, `b` and `c`; the top; and `src`;
/// - the last is read as stating `src`, its `force-include` changing nothing of it.
#[test]
fn a_project_of_hatchling_is_rooted_where_its_build_puts_its_folders() {
    let hatchling = |tool: Option<Value>| file(Some("hatchling.build"), tool);
    let packages = |names: &[&str]| {
        hatchling(Some(nested(
            &["hatch", "build", "targets", "wheel", "packages"],
            list(names),
        )))
    };
    let forced = table(vec![(
        "hatch",
        nested(
            &["build", "targets", "wheel"],
            table(vec![
                ("packages", list(&["src/demo_pkg"])),
                (
                    "force-include",
                    table(vec![("extra/tool.py", text("demo_pkg/tool.py"))]),
                ),
            ]),
        ),
    )]);
    let cases: [(Value, &[&str]); 8] = [
        (hatchling(None), SRC),
        (hatchling(None), FLAT),
        (packages(&["lib/demo_pkg"]), LIB),
        (
            packages(&["src"]),
            &["src/__init__.py", "src/contexts/__init__.py"],
        ),
        (packages(&["b/demo_pkg", "c/two", "a/one"]), THREE),
        (
            hatchling(Some(nested(
                &["hatch", "build", "dev-mode-dirs"],
                list(&["b", "c", "a"]),
            ))),
            THREE,
        ),
        (packages(&[]), SRC),
        (
            hatchling(Some(forced)),
            &["src/demo_pkg/__init__.py", "extra/tool.py"],
        ),
    ];

    assert_eq!(
        each_rooted(&cases),
        [
            Ok(found(&["src"])),
            Ok(found(&[TOP])),
            Ok(found(&["lib"])),
            Ok(found(&[TOP])),
            Ok(found(&["a", "b", "c"])),
            Ok(found(&["a", "b", "c"])),
            Ok(found(&[TOP])),
            Ok(found(&["src"])),
        ]
    );
    let forced = stated(TOP, Some(&cases[7].0), &[]);
    assert_eq!(forced, Reading::Roots(vec!["src".to_owned()]));
}

/// Returns the files of the four other backends' projects that state a key, each with the files beside it: flit-core's module `other_mod` under `src`; `uv_build`'s `module-root` empty and `lib`; poetry-core's `packages` from `lib`, from `b`, `c` and `a`, and none; and pdm-backend's `package-dir` `lib`.
fn stating_keys() -> [(Value, &'static [&'static str]); 7] {
    let stating =
        |backend: &str, keys: &[&str], value: Value| file(Some(backend), Some(nested(keys, value)));
    let poetry = |froms: &[(&str, &str)]| {
        let items = froms
            .iter()
            .map(|(include, from)| table(vec![("include", text(include)), ("from", text(from))]))
            .collect();
        stating(
            "poetry.core.masonry.api",
            &["poetry", "packages"],
            Value::List(items),
        )
    };
    [
        (
            stating(
                "flit_core.buildapi",
                &["flit", "module", "name"],
                text("other_mod"),
            ),
            &["src/other_mod/__init__.py"],
        ),
        (
            stating(
                "uv_build",
                &["uv", "build-backend", "module-root"],
                text(""),
            ),
            FLAT,
        ),
        (
            stating(
                "uv_build",
                &["uv", "build-backend", "module-root"],
                text("lib"),
            ),
            LIB,
        ),
        (poetry(&[("demo_pkg", "lib")]), LIB),
        (
            poetry(&[("demo_pkg", "b"), ("two", "c"), ("one", "a")]),
            THREE,
        ),
        (poetry(&[]), SRC),
        (
            stating("pdm.backend", &["pdm", "build", "package-dir"], text("lib")),
            LIB,
        ),
    ]
}

/// A project of flit-core, `uv_build`, poetry-core or pdm-backend is rooted where a build of it in place puts its folder.
///
/// Scenario: projects at the tree's top, each with no key and its package under `src`, then in its folder; and then: of flit-core, one whose `module.name` is `other_mod`, standing under `src`; of `uv_build`, whose `module-root` is the empty text and `lib`; of poetry-core, whose `packages` take `demo_pkg` from `lib`, three packages from `b`, `c` and `a`, and none, its package under `src`; and of pdm-backend, whose `package-dir` is `lib`. As flit-core 4.2.0, the `uv_build` of uv 0.13.6, poetry-core 2.5.0 and pdm-backend 2.5.0 build each in place, each puts these folders on the path.
///
/// Expected behavior:
/// - each of the four backends roots the project with no key at `src` and at the top;
/// - flit-core's module under `src` is rooted at `src`;
/// - `uv_build`'s are rooted at the top and at `lib`;
/// - poetry-core's at `lib`; at `a`, `b` and `c`, in the order of their paths; and, for its empty `packages`, at `src`, inferred, its file read as stating nothing;
/// - pdm-backend's at `lib`.
#[test]
fn a_project_of_the_four_other_backends_is_rooted_where_its_build_puts_its_folder() {
    let backends = [
        "flit_core.buildapi",
        "uv_build",
        "poetry.core.masonry.api",
        "pdm.backend",
    ];
    let no_key: Vec<(Value, &[&str])> = backends
        .iter()
        .flat_map(|backend| {
            [
                (file(Some(backend), None), SRC),
                (file(Some(backend), None), FLAT),
            ]
        })
        .collect();
    let stated_keys = stating_keys();

    let src_then_top: Vec<_> = (0..4)
        .flat_map(|_| [Ok(found(&["src"])), Ok(found(&[TOP]))])
        .collect();
    assert_eq!(each_rooted(&no_key), src_then_top);
    let rooted = each_rooted(&stated_keys);
    assert_eq!(rooted[0], Ok(found(&["src"])));
    assert_eq!(rooted[1..3], [Ok(found(&[TOP])), Ok(found(&["lib"]))]);
    assert_eq!(
        rooted[3..6],
        [
            Ok(found(&["lib"])),
            Ok(found(&["a", "b", "c"])),
            Ok(found(&["src"]))
        ]
    );
    let empty = stated(TOP, Some(&stated_keys[5].0), &[]);
    assert_eq!(empty, Reading::Nothing);
    assert_eq!(rooted[6], Ok(found(&["lib"])));
}
