// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project's file states where this version does not read its form (1.31): the project is passed over, and its root inferred (1.19).

use super::super::super::{Reading, TOP, Value, Why, stated};
use super::{
    DEV_DIRS, FLAT, Held, Keyed, LIB, MODULE, MODULES, PACKAGE_DIR, PACKAGES, SRC, WHEEL, WHERE,
    each_held, file, found, hatch, lib_dir, list, st, table, text,
};

/// Returns what a file of a form that is not read gives: the reading, `inferred` as the root, and the project passed over for its form.
fn not_read(inferred: &str) -> Held {
    (Reading::NotRead, Ok(found(&[inferred])), Some(Why::NotRead))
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
/// Scenario: projects at the tree's top, each with its package under `lib` unless said: of the backend `maturin`, its package in its folder; of hatchling, giving each of the build's `sources`, `only-include` and `dev-mode-exact` and the wheel's `sources`, `only-include` and `dev-mode-dirs`; giving the wheel's `dev-mode-dirs` of `src` beside the build's of `lib`, which a build in place passes over for the wheel's; whose wheel's `packages` name `data/assets`, which holds a JSON file alone; `lib/demo`, beside which `lib/demo_pkg` stands; and `pkg`, which holds `pkg/.py` alone, a file named `.py` alone; and of flit-core, whose module `nowhere` stands in no folder, its package in its folder, and whose module `demo_pkg` stands both under `src` and in its folder.
///
/// Expected behavior:
/// - each of the thirteen is read as not read: a file named `.py` alone is no file that a package holds;
/// - each is rooted at the top, inferred, as no file of it stands under `src`, but the eighth and the last, rooted at `src`, inferred.
#[test]
fn a_form_of_another_backend_that_this_version_does_not_read_leaves_the_root_inferred() {
    let flit = |name: &str| file(Some("flit_core.buildapi"), vec![(MODULE, text(name))]);
    let mut cases: Vec<(Value, &[&str])> = vec![(file(Some("maturin"), Vec::new()), FLAT)];
    cases.extend(
        HATCH_FORMS
            .iter()
            .map(|keys| (hatch(vec![(*keys, list(&["lib"]))]), LIB)),
    );
    let wheel_dirs: Keyed<'_> = (HATCH_FORMS[5], list(&["src"]));
    let lib_and_src: &[&str] = &["lib/demo_pkg/__init__.py", "src/x.py"];
    cases.extend([
        (
            hatch(vec![(DEV_DIRS, list(&["lib"])), wheel_dirs]),
            lib_and_src,
        ),
        (
            hatch(vec![(WHEEL, list(&["data/assets"]))]),
            &["lib/demo_pkg/__init__.py", "data/assets/x.json"],
        ),
        (hatch(vec![(WHEEL, list(&["lib/demo"]))]), LIB),
        (
            hatch(vec![(WHEEL, list(&["pkg"]))]),
            &["lib/demo_pkg/__init__.py", "pkg/.py"],
        ),
        (flit("nowhere"), FLAT),
        (
            flit("demo_pkg"),
            &["demo_pkg/__init__.py", "src/demo_pkg/__init__.py"],
        ),
    ]);

    let got = each_held(&cases);

    let mut inferred = vec![not_read(TOP); 13];
    inferred[7] = not_read("src");
    inferred[12] = not_read("src");
    assert_eq!(got, inferred);
}

/// A file beside which setuptools' own files stand is read for the files in the project's folder, not the tree's top.
///
/// Scenario: a project of `setuptools.build_meta` at `p` that states no key, its package in its folder: with a `setup.py` in its folder, with a `setup.cfg` there, and with a `setup.py` and a `setup.cfg` at the tree's top alone.
///
/// Expected behavior:
/// - the first two are read as not read, and the third as stating nothing.
#[test]
fn setuptools_own_files_are_looked_for_in_the_project_s_folder() {
    let file = st(Vec::new());
    let reading = |beside: &[&str]| {
        let mut paths: Vec<String> = beside.iter().map(|path| (*path).to_owned()).collect();
        paths.extend([
            "p/demo_pkg/__init__.py".to_owned(),
            "p/pyproject.toml".to_owned(),
        ]);
        stated("p", Some(&file), &paths)
    };

    let readings = [
        reading(&["p/setup.py"]),
        reading(&["p/setup.cfg"]),
        reading(&["setup.py", "setup.cfg"]),
    ];

    assert_eq!(
        readings,
        [Reading::NotRead, Reading::NotRead, Reading::Nothing]
    );
}
