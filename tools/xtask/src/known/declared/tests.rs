// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of which file a `mod` line names, which file is a root by its
//! place, and which lines a change takes away.

use super::{Roots, Taken, Unhooked, gained, places, twin, unhooked};
use crate::known::facts::{Declared, Facts};

/// The folders of two crates, one of them in the other's folder.
fn roots() -> Roots {
    Roots {
        folders: vec!["crates/a".to_owned(), "crates/a/tools/b".to_owned()],
        sources: Vec::new(),
    }
}

fn declared(name: &str, skips: &[&str]) -> Declared {
    Declared {
        name: name.to_owned(),
        line: 3,
        nested: false,
        path: None,
        skips: skips.iter().map(|skip| (*skip).to_owned()).collect(),
    }
}

/// A file that cargo names as a target's source is a root wherever it
/// stands, and declares its `mod`s beside it.
///
/// Scenario: the crate at `crates/a` builds its library from
/// `crates/a/src/root.rs`, as a `[lib] path` gives it, which cargo's
/// description names; that file declares `mod output;`, and a file of the
/// same name that no target builds, in another folder, declares the same.
///
/// Expected behavior:
/// - `crates/a/src/root.rs` is a root, and `crates/a/src/other/root.rs` is not;
/// - the library's `mod output;` names `crates/a/src/output.rs` or
///   `crates/a/src/output/mod.rs`, beside it;
/// - the other file's names `crates/a/src/other/root/output.rs` or
///   `…/root/output/mod.rs` first.
#[test]
fn a_file_that_cargo_names_as_a_target_s_source_is_a_root_wherever_it_stands() {
    let roots = Roots {
        sources: vec!["crates/a/src/root.rs".to_owned()],
        ..roots()
    };
    let output = declared("output", &[]);

    let beside = places(&roots, "crates/a/src/root.rs", &output);
    let nested = places(&roots, "crates/a/src/other/root.rs", &output);

    assert!(roots.is_root("crates/a/src/root.rs"));
    assert!(!roots.is_root("crates/a/src/other/root.rs"));
    assert_eq!(
        beside,
        [vec![
            "crates/a/src/output.rs".to_owned(),
            "crates/a/src/output/mod.rs".to_owned()
        ]]
    );
    assert_eq!(
        nested.first(),
        Some(&vec![
            "crates/a/src/other/root/output.rs".to_owned(),
            "crates/a/src/other/root/output/mod.rs".to_owned()
        ])
    );
}

/// A file is a target's root by its place in its crate, and by no other
/// where cargo names no other source.
///
/// Scenario: files of a crate at `crates/a`, of a crate inside it at
/// `crates/a/tools/b`, and of no crate, for crates whose targets' sources
/// cargo names none.
///
/// Expected behavior:
/// - `src/lib.rs`, `src/main.rs` and `build.rs` are roots;
/// - a file of `tests/`, `benches/`, `examples/` or `src/bin/` is a root,
///   and so is `main.rs` in a folder there;
/// - a file deeper in such a folder, a file of `src/`, a file that is not
///   Rust and a file of no crate are not;
/// - a file is placed in the crate nearest to it.
#[test]
fn a_file_is_a_root_by_its_place_in_its_crate_and_by_no_other() {
    let roots = roots();

    for root in [
        "crates/a/src/lib.rs",
        "crates/a/src/main.rs",
        "crates/a/build.rs",
        "crates/a/tests/it.rs",
        "crates/a/tests/it/main.rs",
        "crates/a/benches/speed.rs",
        "crates/a/examples/show/main.rs",
        "crates/a/src/bin/tool.rs",
        "crates/a/src/bin/tool/main.rs",
        "crates/a/tools/b/tests/it.rs",
    ] {
        assert!(roots.is_root(root), "{root}");
    }
    for other in [
        "crates/a/tests/it/renamed.rs",
        "crates/a/tests/it/mod.rs",
        "crates/a/tests/it/deep/main.rs",
        "crates/a/src/output/mod.rs",
        "crates/a/src/tests.rs",
        "crates/a/tests/notes.md",
        "crates/a/tools/b/it.rs",
        "tests/it.rs",
    ] {
        assert!(!roots.is_root(other), "{other}");
    }
}

/// The file of a declared `mod` is looked for where Rust looks for it.
///
/// Scenario: `mod tests;` declared in `lib.rs`, in `mod.rs`, in `main.rs`,
/// in a `main.rs` and a `lib.rs` that are no root by their place, in a root
/// of tests named otherwise, in a file that is none of these, in a file of
/// no folder, and with a `#[path]`.
///
/// Expected behavior:
/// - from `lib.rs`, `mod.rs`, `main.rs` and a root by its place: beside the
///   file alone, `tests.rs` then `tests/mod.rs`;
/// - from any other file: in the folder of that file's own name first, then
///   beside it;
/// - with a path: that one file, from the declaring file's folder.
#[test]
fn the_file_of_a_declared_mod_is_looked_for_where_rust_looks_for_it() {
    let roots = roots();
    let tests = declared("tests", &[]);
    let pathed = Declared {
        path: Some("../x/t.rs".to_owned()),
        ..declared("tests", &[])
    };
    let pair = |folder: &str| {
        vec![
            format!("{folder}/tests.rs"),
            format!("{folder}/tests/mod.rs"),
        ]
    };
    let of = |parent: &str| places(&roots, parent, &tests);

    assert_eq!(of("crates/a/src/lib.rs"), [pair("crates/a/src")]);
    assert_eq!(of("crates/a/src/o/mod.rs"), [pair("crates/a/src/o")]);
    assert_eq!(of("crates/a/tests/it/main.rs"), [pair("crates/a/tests/it")]);
    assert_eq!(of("crates/a/src/deep/main.rs"), [pair("crates/a/src/deep")]);
    assert_eq!(of("crates/a/src/deep/lib.rs"), [pair("crates/a/src/deep")]);
    assert_eq!(of("crates/a/tests/it.rs"), [pair("crates/a/tests")]);
    assert_eq!(
        of("crates/a/src/o.rs"),
        [pair("crates/a/src/o"), pair("crates/a/src")]
    );
    assert_eq!(
        of("crates/a/tests/it/renamed.rs"),
        [pair("crates/a/tests/it/renamed"), pair("crates/a/tests/it")]
    );
    assert_eq!(
        of("b.rs"),
        [
            vec!["b/tests.rs".to_owned(), "b/tests/mod.rs".to_owned()],
            vec!["tests.rs".to_owned(), "tests/mod.rs".to_owned()],
        ]
    );
    assert_eq!(
        places(&roots, "crates/a/src/o.rs", &pathed),
        [vec!["crates/a/x/t.rs".to_owned()]]
    );
}

/// A `mod` line that the change removes or puts under a skip is found, and
/// one that it keeps or frees is not.
///
/// Scenario: the base declares `kept`, `gone`, `off` under no skip, `freed`
/// under `#[cfg(unix)]`, `moved` under a `#[path]`, `wrapped` under no
/// skip, and `deep` inside a `mod` with a body; the change keeps the first,
/// drops the second, puts the third under `#[cfg(any())]`, takes the skip
/// from the fourth, gives the fifth another path, moves the sixth into a
/// `mod` with a body, and drops the seventh.
///
/// Expected behavior:
/// - `gone` is removed, and `off` is put under its skip, each with the
///   declaring file;
/// - `moved` is removed: a `mod` of the same name with another path is
///   another line;
/// - `wrapped` is removed: a nested line of its name is no line of the file;
/// - `kept` and `freed` are not found, and `deep` is not followed.
#[test]
fn a_mod_line_removed_or_put_under_a_skip_is_found() {
    let moved = |path: &str| Declared {
        path: Some(path.to_owned()),
        ..declared("moved", &[])
    };
    let deep = Declared {
        nested: true,
        ..declared("deep", &[])
    };
    let base = Facts {
        tests: Vec::new(),
        declared: vec![
            declared("kept", &[]),
            declared("gone", &[]),
            declared("off", &[]),
            declared("freed", &["#[cfg(unix)]"]),
            moved("a.rs"),
            declared("wrapped", &[]),
            deep,
        ],
    };
    let wrapped = Declared {
        nested: true,
        ..declared("wrapped", &[])
    };
    let head = Facts {
        tests: Vec::new(),
        declared: vec![
            declared("kept", &[]),
            declared("off", &["#[cfg(any())]"]),
            declared("freed", &[]),
            moved("b.rs"),
            wrapped,
        ],
    };
    let line = |name: &str, how: Taken| Unhooked {
        name: name.to_owned(),
        parent: "src/lib.rs".to_owned(),
        how,
    };

    let found: Vec<Unhooked> = unhooked("src/lib.rs", &base, &head)
        .into_iter()
        .map(|(_, line)| line)
        .collect();

    assert_eq!(
        found,
        [
            line("gone", Taken::Removed),
            line("off", Taken::Skipped("#[cfg(any())]".to_owned())),
            line("moved", Taken::Removed),
            line("wrapped", Taken::Removed),
        ]
    );
}

/// The skip that a line gains is the first that the base does not hold.
///
/// Scenario: skips held before and now: the same; one more now; one fewer
/// now; another in place of the one before.
///
/// Expected behavior:
/// - nothing is gained by the same skips, or by fewer;
/// - the one more is gained, and so is the one that takes another's place.
#[test]
fn the_skip_that_a_line_gains_is_the_first_that_the_base_does_not_hold() {
    let texts =
        |skips: &[&str]| -> Vec<String> { skips.iter().map(|skip| (*skip).to_owned()).collect() };
    let (unix, any, ignore) = ("#[cfg(unix)]", "#[cfg(any())]", "#[ignore]");

    assert_eq!(gained(&texts(&[unix]), &texts(&[unix])), None);
    assert_eq!(gained(&texts(&[unix, ignore]), &texts(&[unix])), None);
    assert_eq!(
        gained(&texts(&[unix]), &texts(&[unix, ignore])),
        Some(ignore.to_owned())
    );
    assert_eq!(
        gained(&texts(&[unix]), &texts(&[any])),
        Some(any.to_owned())
    );
}

/// The two files that one `mod` line may name are each other's twin.
///
/// Scenario: a file named for its `mod`, a `mod.rs` in a folder, and a file
/// that is not Rust.
///
/// Expected behavior:
/// - `o/tests.rs` and `o/tests/mod.rs` are each the other's twin;
/// - a file that is not Rust has none.
#[test]
fn the_two_files_that_one_mod_line_may_name_are_each_other_s_twin() {
    assert_eq!(twin("o/tests.rs").as_deref(), Some("o/tests/mod.rs"));
    assert_eq!(twin("o/tests/mod.rs").as_deref(), Some("o/tests.rs"));
    assert_eq!(twin("o/notes.md"), None);
}

/// Cargo runs no test of a build script, an example or a bench, by their
/// place.
///
/// Scenario: files of a crate at `crates/a`, and one of no crate.
///
/// Expected behavior:
/// - `build.rs`, and every file of `examples/` and of `benches/`, a root or
///   not, is a file where cargo runs no test;
/// - a file of `src/`, of `src/bin/` and of `tests/` is not, nor a file
///   named for such a folder, nor a file of no crate.
#[test]
fn cargo_runs_no_test_of_a_build_script_an_example_or_a_bench() {
    let roots = roots();

    for untested in [
        "crates/a/build.rs",
        "crates/a/examples/show.rs",
        "crates/a/examples/show/main.rs",
        "crates/a/examples/show/part.rs",
        "crates/a/benches/speed.rs",
    ] {
        assert!(roots.untested(untested), "{untested}");
    }
    for tested in [
        "crates/a/src/lib.rs",
        "crates/a/src/main.rs",
        "crates/a/src/bin/tool.rs",
        "crates/a/tests/it.rs",
        "crates/a/tests/it/main.rs",
        "crates/a/src/examples.rs",
        "crates/a/src/build.rs",
        "examples/show.rs",
    ] {
        assert!(!roots.untested(tested), "{tested}");
    }
}
