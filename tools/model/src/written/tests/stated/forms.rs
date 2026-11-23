// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states where this version does not read its form (1.31): the root is inferred.

use super::super::super::{Reading, TOP, Value};
use super::{
    DEV_DIRS, FLAT, Held, Keyed, LIB, MODULE, MODULES, PACKAGE_DIR, PACKAGES, SRC, WHEEL, WHERE,
    each_held, file, found, hatch, lib_dir, list, st, table, text,
};

/// Returns what a file of a form that is not read gives: the reading, and `inferred` as the root.
fn not_read(inferred: &str) -> Held {
    (Reading::NotRead, Ok(found(&[inferred])))
}

/// A project of setuptools whose file states its layout in a form that this version does not read is not read, and its root is inferred, whatever else the file states.
///
/// Scenario: projects of `setuptools.build_meta` at the tree's top, each with its package in its folder unless said: with a `setup.py` beside the file, and with a `setup.cfg`; whose `package-dir` gives `demo_pkg` the folder `code/inner`; whose `where` is empty, its package under `src`; whose `packages` is an empty list, and an empty table; whose `py-modules` is empty; whose `package-dir` gives the empty name `lib` beside a `find` with no `where`, its package under `lib`; whose `where` is `src`, its package there, beside a `setup.py`; whose `packages` lists the package beside an empty `py-modules`; and whose `package-dir` gives the empty name `lib`, its package there, beside an empty `packages`.
///
/// Expected behavior:
/// - each of the eleven is read as not read;
/// - the roots of the fourth and of the ninth are `src`, inferred, and those of the others the top, inferred.
#[test]
fn a_form_of_setuptools_that_this_version_does_not_read_leaves_the_root_inferred() {
    let find = || table(vec![("find", table(Vec::new()))]);
    let cases: [(Value, &[&str]); 11] = [
        (st(Vec::new()), &["demo_pkg/__init__.py", "setup.py"]),
        (st(Vec::new()), &["demo_pkg/__init__.py", "setup.cfg"]),
        (
            st(vec![(
                PACKAGE_DIR,
                table(vec![("demo_pkg", text("code/inner"))]),
            )]),
            &["code/inner/__init__.py"],
        ),
        (st(vec![(WHERE, list(&[]))]), SRC),
        (st(vec![(PACKAGES, list(&[]))]), FLAT),
        (st(vec![(PACKAGES, table(Vec::new()))]), FLAT),
        (st(vec![(MODULES, list(&[]))]), FLAT),
        (st(vec![(PACKAGE_DIR, lib_dir()), (PACKAGES, find())]), LIB),
        (
            st(vec![(WHERE, list(&["src"]))]),
            &["src/demo_pkg/__init__.py", "setup.py"],
        ),
        (
            st(vec![(PACKAGES, list(&["demo_pkg"])), (MODULES, list(&[]))]),
            FLAT,
        ),
        (
            st(vec![(PACKAGE_DIR, lib_dir()), (PACKAGES, list(&[]))]),
            LIB,
        ),
    ];

    let got = each_held(&cases);

    let mut inferred = vec![not_read(TOP); 11];
    inferred[3] = not_read("src");
    inferred[8] = not_read("src");
    assert_eq!(got, inferred);
}

/// hatchling's keys that place files in a way that this version does not read.
const HATCH_FORMS: [&[&str]; 6] = [
    &["tool", "hatch", "build", "sources"],
    &["tool", "hatch", "build", "only-include"],
    &["tool", "hatch", "build", "dev-mode-exact"],
    &["tool", "hatch", "build", "targets", "wheel", "sources"],
    &["tool", "hatch", "build", "targets", "wheel", "only-include"],
    &[
        "tool",
        "hatch",
        "build",
        "targets",
        "wheel",
        "dev-mode-dirs",
    ],
];

/// A project of another backend whose file states its layout in a form that this version does not read is not read, and its root is inferred.
///
/// Scenario: projects at the tree's top, each with its package under `lib` unless said: of the backend `maturin`, its package in its folder; of hatchling, giving each of the build's `sources`, `only-include` and `dev-mode-exact` and the wheel's `sources`, `only-include` and `dev-mode-dirs`; giving an empty `dev-mode-dirs`; giving `dev-mode-dirs` of `lib` beside the wheel's `sources`; whose wheel's `packages` name `data/assets`, which holds a JSON file alone; and `lib/demo`, beside which `lib/demo_pkg` stands; and of flit-core, whose module `nowhere` stands in no folder, its package in its folder, and whose module `demo_pkg` stands both under `src` and in its folder.
///
/// Expected behavior:
/// - each of the thirteen is read as not read;
/// - each is rooted at the top, inferred, as no file of it stands under `src`, but the last, rooted at `src`, inferred.
#[test]
fn a_form_of_another_backend_that_this_version_does_not_read_leaves_the_root_inferred() {
    let flit = |name: &str| file(Some("flit_core.buildapi"), vec![(MODULE, text(name))]);
    let mut cases: Vec<(Value, &[&str])> = vec![(file(Some("maturin"), Vec::new()), FLAT)];
    cases.extend(
        HATCH_FORMS
            .iter()
            .map(|keys| (hatch(vec![(*keys, list(&["lib"]))]), LIB)),
    );
    let sources: Keyed<'_> = (HATCH_FORMS[3], table(vec![("lib", text(""))]));
    cases.extend([
        (hatch(vec![(DEV_DIRS, list(&[]))]), LIB),
        (hatch(vec![(DEV_DIRS, list(&["lib"])), sources]), LIB),
        (
            hatch(vec![(WHEEL, list(&["data/assets"]))]),
            &["lib/demo_pkg/__init__.py", "data/assets/x.json"],
        ),
        (hatch(vec![(WHEEL, list(&["lib/demo"]))]), LIB),
        (flit("nowhere"), FLAT),
        (
            flit("demo_pkg"),
            &["demo_pkg/__init__.py", "src/demo_pkg/__init__.py"],
        ),
    ]);

    let got = each_held(&cases);

    let mut inferred = vec![not_read(TOP); 13];
    inferred[12] = not_read("src");
    assert_eq!(got, inferred);
}
