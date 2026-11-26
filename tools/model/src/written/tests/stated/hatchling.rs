// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a project of hatchling states of its roots by its `dev-mode-dirs`, and by its packages where it does not stand at the tree's top (1.26).

use super::super::super::{Empty, Reading, TOP, Value, stated};
use super::{
    BUILD_PACKAGES, DEV_DIRS, Keyed, LIB, THREE, WHEEL, dropping, each_held, hatch, list, nothing,
    table, text,
};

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
            dropping(&["a", "b", "c"]),
            dropping(&[TOP, "-x"]),
            dropping(&["a", "b", "c"]),
            dropping(&["lib"]),
        ]
    );
    assert_eq!(got[4..6], [dropping(&["lib"]), dropping(&["src"])]);
}

/// A project of hatchling whose `dev-mode-dirs` name a folder is rooted at those folders whatever else its file states, and one whose `dev-mode-dirs` name none is read by its packages.
///
/// Scenario: projects of `hatchling.build` at the tree's top, each with its package under `lib`, as hatchling 1.33.0 builds each in place, whose `dev-mode-dirs` are `lib` beside each of: the wheel's `packages` naming the empty text; a build-level `packages` that is a text; the wheel's `packages` naming `.`; the wheel's `sources`; the wheel's `only-include`; `dev-mode-exact`; and the build's `sources`; and whose `dev-mode-dirs` are empty, alone and beside the wheel's `packages` naming `lib/demo_pkg`.
///
/// Expected behavior:
/// - each of the seven beside `dev-mode-dirs` states `lib`, as the build puts it;
/// - the empty `dev-mode-dirs` alone state nothing, rooted at the top, inferred, and beside the wheel's `packages` state `lib`.
#[test]
fn a_project_of_hatchling_with_dev_mode_dirs_is_rooted_there_whatever_else_its_file_states() {
    let beside = |keyed: Keyed<'static>| hatch(vec![(DEV_DIRS, list(&["lib"])), keyed]);
    let sources: &'static [&'static str] =
        &["tool", "hatch", "build", "targets", "wheel", "sources"];
    let only: &'static [&'static str] =
        &["tool", "hatch", "build", "targets", "wheel", "only-include"];
    let exact: &'static [&'static str] = &["tool", "hatch", "build", "dev-mode-exact"];
    let build_sources: &'static [&'static str] = &["tool", "hatch", "build", "sources"];
    let cases: [(Value, &[&str]); 9] = [
        (beside((WHEEL, list(&[""]))), LIB),
        (beside((BUILD_PACKAGES, text("x"))), LIB),
        (beside((WHEEL, list(&["."]))), LIB),
        (beside((sources, table(vec![("lib", text(""))]))), LIB),
        (beside((only, list(&["lib/demo_pkg"]))), LIB),
        (beside((exact, Value::Other)), LIB),
        (beside((build_sources, table(vec![("lib", text(""))]))), LIB),
        (hatch(vec![(DEV_DIRS, list(&[]))]), LIB),
        (
            hatch(vec![
                (DEV_DIRS, list(&[])),
                (WHEEL, list(&["lib/demo_pkg"])),
            ]),
            LIB,
        ),
    ];

    let got = each_held(&cases);

    assert_eq!(got[0..7], vec![dropping(&["lib"]); 7]);
    assert_eq!(got[7..9], [nothing(TOP), dropping(&["lib"])]);
}

/// A project of hatchling that does not stand at the tree's top is rooted from its own folder.
///
/// Scenario: a project at `p`, of `hatchling.build`, its package `demo_pkg` in its folder and under `src`, whose wheel's `packages` name `.`, the project's folder; `demo_pkg`; and `src/demo_pkg`.
///
/// Expected behavior:
/// - the first two state `p`, the project's folder, and the last `p/src`.
#[test]
fn a_project_of_hatchling_away_from_the_top_is_rooted_from_its_folder() {
    let paths = vec![
        "p/demo_pkg/__init__.py".to_owned(),
        "p/src/demo_pkg/__init__.py".to_owned(),
        "p/pyproject.toml".to_owned(),
    ];
    let reading = |names: &[&str]| {
        let file = hatch(vec![(WHEEL, list(names))]);
        stated("p", Some(&file), &paths)
    };

    let readings = [
        reading(&["."]),
        reading(&["demo_pkg"]),
        reading(&["src/demo_pkg"]),
    ];

    let stating = |folder: &str| Reading::Roots(vec![folder.to_owned()], Empty::Dropped);
    assert_eq!(readings, [stating("p"), stating("p"), stating("p/src")]);
}
