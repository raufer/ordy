// SPDX-License-Identifier: MIT OR Apache-2.0
//! A `mod` line that the change removes, on the fake machine: the file it
//! declared is found and read at the base, and so is each file that one
//! declares in turn.

use super::reader::{base, declared_at, head, machine, read_at, test_at};
use crate::fake::{exits, run};

/// A `mod` line that the change removes takes the tests of its file with
/// it, though the change does not touch that file.
///
/// Scenario: the base's `lib.rs` declares `mod tests;` and the change's does
/// not; `tests.rs` beside it, which the change does not touch, holds two
/// tests at the base and declares `mod deep;`, whose file `tests/deep.rs`
/// holds one more.
///
/// Expected behavior:
/// - the file that the `mod` declared is looked for beside `lib.rs`, and
///   read at the base, and so is the file that it declares in turn;
/// - each of the three tests is one `TEST-016` finding at its own file,
///   which says that it is not compiled, and whose fix names the test there.
#[test]
fn a_mod_line_that_the_change_removes_takes_the_tests_of_its_file_with_it() {
    let (lib, tests) = ("tools/xtask/src/lib.rs", "tools/xtask/src/tests.rs");
    let first = [
        read_at(&head(lib)),
        read_at(&base(lib)),
        declared_at(&base(lib), "tests"),
    ];
    let deep = "tools/xtask/src/tests/deep.rs";
    let second = [
        read_at(&base(tests)),
        test_at(&base(tests), "one", 1),
        test_at(&base(tests), "two", 2),
        declared_at(&base(tests), "deep"),
    ];
    let third = [read_at(&base(deep)), test_at(&base(deep), "three", 3)];
    let fake = machine("M\0tools/xtask/src/lib.rs\0", &[lib], &first)
        .answering(
            "-- tools/xtask/src/tests.rs tools/xtask/src/tests/mod.rs",
            exits(0, "tools/xtask/src/tests.rs\0"),
        )
        .answering(
            &format!("--json=stream -- {}", base(tests)),
            exits(0, &second.join("\n")),
        )
        .answering(
            "-- tools/xtask/src/tests/deep.rs tools/xtask/src/tests/deep/mod.rs",
            exits(0, "tools/xtask/src/tests/deep.rs\0"),
        )
        .answering(
            &format!("--json=stream -- {}", base(deep)),
            exits(0, &third.join("\n")),
        );

    let run = run("verify --fast", &fake);

    assert_eq!(
        run.out,
        [
            "[TEST-016] tools/xtask/src/tests.rs:11: The change removes `mod tests;` from `tools/xtask/src/lib.rs`, so the test `one` of this file is not compiled, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: tools/xtask/src/tests.rs::one <reason>` to a commit of the branch.",
            "[TEST-016] tools/xtask/src/tests.rs:21: The change removes `mod tests;` from `tools/xtask/src/lib.rs`, so the test `two` of this file is not compiled, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: tools/xtask/src/tests.rs::two <reason>` to a commit of the branch.",
            "[TEST-016] tools/xtask/src/tests/deep.rs:31: The change removes `mod tests;` from `tools/xtask/src/lib.rs`, so the test `three` of this file is not compiled, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: tools/xtask/src/tests/deep.rs::three <reason>` to a commit of the branch.",
        ]
    );
}

/// A test that the change removes from a file whose `mod` line it also
/// removes is reported once, as removed.
///
/// Scenario: the change removes `mod tests;` from `lib.rs`, and in
/// `tests.rs` it removes the test `one` and keeps the test `two`.
///
/// Expected behavior:
/// - `one` is one finding, as removed, and not a second one as not
///   compiled;
/// - `two` is one finding, as not compiled.
#[test]
fn a_test_removed_from_a_file_that_is_unhooked_too_is_reported_once() {
    let (lib, tests) = ("tools/xtask/src/lib.rs", "tools/xtask/src/tests.rs");
    let scan = [
        read_at(&head(lib)),
        read_at(&head(tests)),
        read_at(&base(lib)),
        read_at(&base(tests)),
        declared_at(&base(lib), "tests"),
        test_at(&base(tests), "one", 1),
        test_at(&base(tests), "two", 2),
        test_at(&head(tests), "two", 2),
    ];
    let fake = machine(
        "M\0tools/xtask/src/lib.rs\0M\0tools/xtask/src/tests.rs\0",
        &[lib, tests],
        &scan,
    );

    let run = run("verify --fast", &fake);

    let told: Vec<(&str, bool)> = run
        .out
        .iter()
        .filter_map(|line| line.split_once(": "))
        .map(|(head, rest)| (head, rest.starts_with("The change removes the test")))
        .collect();
    assert_eq!(
        told,
        [
            ("[TEST-016] tools/xtask/src/tests.rs:1", true),
            ("[TEST-016] tools/xtask/src/tests.rs:21", false),
        ]
    );
}
