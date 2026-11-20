// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the weakened-test judgment, on facts written by hand.

use super::{Weakened, Weakening, candidates, compare, findings, holds_tests, unhooked};
use crate::known::branch::Trailer;
use crate::known::facts::{Declared, Facts, Test};

fn test(name: &str, line: u32, oracles: usize) -> Test {
    Test {
        name: name.to_owned(),
        line,
        oracles,
        skips: Vec::new(),
    }
}

fn skipped(name: &str, line: u32, oracles: usize, skip: &str) -> Test {
    Test {
        skips: vec![skip.to_owned()],
        ..test(name, line, oracles)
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

fn trailer(key: &str, value: &str) -> Trailer {
    Trailer {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

/// The files read are the Rust files, and no other.
///
/// Scenario: a Rust source, a Rust file of tests, a manifest, a recorded
/// case and a file with no extension.
///
/// Expected behavior:
/// - the two Rust files hold tests that `TEST-016` reads;
/// - the three others do not.
#[test]
fn the_files_read_are_the_rust_files() {
    assert!(holds_tests("tools/xtask/src/finding.rs"));
    assert!(holds_tests("tools/xtask/tests/verify/contract.rs"));
    assert!(!holds_tests("tools/xtask/Cargo.toml"));
    assert!(!holds_tests("tools/xtask/tests/verify/cases/planted.txt"));
    assert!(!holds_tests("LICENSE-MIT"));
}

/// A test removed, skipped or asserting less is found, and one kept as it
/// was is not.
///
/// Scenario: the base holds five tests; the change keeps one, drops one,
/// puts one under `#[ignore]`, takes two oracles from one, takes the one
/// oracle from a test that keeps the skip it had, and adds a skipped test.
///
/// Expected behavior:
/// - the dropped test is `Removed`, at line 1;
/// - the ignored test is `Skipped`, at its line in the change, by its skip;
/// - each test with fewer oracles is `Loosened`, with both counts;
/// - the kept test and the added one are not found, and the skip that the
///   base already holds is no finding.
#[test]
fn a_test_removed_skipped_or_asserting_less_is_found_and_one_kept_is_not() {
    let base = [
        test("tests::kept", 3, 2),
        test("tests::gone", 9, 1),
        test("tests::ignored", 12, 1),
        test("tests::looser", 20, 3),
        skipped("tests::was_skipped", 30, 1, "#[ignore]"),
    ];
    let head = [
        test("tests::kept", 3, 2),
        skipped("tests::ignored", 8, 1, "#[ignore]"),
        test("tests::looser", 14, 1),
        skipped("tests::was_skipped", 22, 0, "#[ignore]"),
        skipped("tests::added", 40, 0, "#[ignore]"),
    ];
    let found = |test: &str, line: u32, how: Weakening| Weakened {
        test: test.to_owned(),
        line,
        how,
    };

    assert_eq!(
        compare(&base, &head),
        [
            found("tests::gone", 1, Weakening::Removed),
            found(
                "tests::ignored",
                8,
                Weakening::Skipped("#[ignore]".to_owned())
            ),
            found(
                "tests::looser",
                14,
                Weakening::Loosened {
                    before: 3,
                    after: 1
                }
            ),
            found(
                "tests::was_skipped",
                22,
                Weakening::Loosened {
                    before: 1,
                    after: 0
                }
            ),
        ]
    );
}

/// A skip whose text the base does not hold is a finding, and a skip that
/// the change takes away is none.
///
/// Scenario: a test under `#[cfg(unix)]` at the base; the change makes that
/// `#[cfg(any())]`, then keeps it and adds `#[ignore]`, then removes it.
///
/// Expected behavior:
/// - the changed skip is found, by its text in the change;
/// - the added skip is found, by its own text;
/// - the removed skip is no finding.
#[test]
fn a_skip_whose_text_the_base_does_not_hold_is_found_and_one_taken_away_is_not() {
    let base = [skipped("t", 3, 1, "#[cfg(unix)]")];
    let hows = |head: Test| -> Vec<Weakening> {
        compare(&base, &[head])
            .into_iter()
            .map(|found| found.how)
            .collect()
    };
    let both = Test {
        skips: vec!["#[cfg(unix)]".to_owned(), "#[ignore]".to_owned()],
        ..test("t", 3, 1)
    };

    assert_eq!(
        hows(skipped("t", 3, 1, "#[cfg(any())]")),
        [Weakening::Skipped("#[cfg(any())]".to_owned())]
    );
    assert_eq!(hows(both), [Weakening::Skipped("#[ignore]".to_owned())]);
    assert_eq!(hows(test("t", 3, 1)), []);
}

/// Two tests of one name are matched in their order.
///
/// Scenario: the base holds two tests named `works`, the first with two
/// oracles and the second with one; the change holds the same two, and then
/// the first alone.
///
/// Expected behavior:
/// - with both kept, nothing is found: the first is not matched with the
///   second, which holds fewer oracles;
/// - with the second gone, exactly one test is found, and it is `Removed`.
#[test]
fn two_tests_of_one_name_are_matched_in_order_and_the_second_gone_is_found() {
    let base = [test("works", 3, 2), test("works", 9, 1)];

    assert_eq!(compare(&base, &base), []);
    assert_eq!(
        compare(&base, &base[..1])
            .into_iter()
            .map(|found| found.how)
            .collect::<Vec<_>>(),
        [Weakening::Removed]
    );
}

/// A trailer names one test, and admits it alone.
///
/// Scenario: two tests are removed, `tests::gone` and `tests::gone_too`,
/// whose ids share a prefix; a trailer names one, then the other.
///
/// Expected behavior:
/// - with `tests::gone` named, the one finding is of `tests::gone_too`,
///   and its fix prints the trailer that would name it;
/// - with `tests::gone_too` named, the one finding is of `tests::gone`.
#[test]
fn a_trailer_names_one_test_and_admits_it_alone() {
    let weakened = [
        Weakened {
            test: "tests::gone".to_owned(),
            line: 1,
            how: Weakening::Removed,
        },
        Weakened {
            test: "tests::gone_too".to_owned(),
            line: 1,
            how: Weakening::Removed,
        },
    ];
    let named = |value: &str| {
        findings("a.rs", &weakened, &[trailer("Test-Change", value)])
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
    };

    assert_eq!(
        named("a.rs::tests::gone folded into `tests::kept`"),
        [
            "[TEST-016] a.rs:1: The change removes the test `tests::gone_too`, which the base holds, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test and change the code, or add the trailer `Test-Change: a.rs::tests::gone_too <reason>` to a commit of the branch."
        ]
    );
    assert_eq!(
        named("a.rs::tests::gone_too folded into `tests::kept`")
            .iter()
            .map(|line| line.contains("`tests::gone`"))
            .collect::<Vec<bool>>(),
        [true]
    );
}

/// A trailer answers for each kind of weakening when it names the test and
/// gives a reason, and for none otherwise.
///
/// Scenario: one test of `a b.rs`, a path with a space, is in turn removed,
/// skipped, loosened, and left with no `mod` line; a commit carries a
/// `Test-Change` trailer that names it with a reason, then one that names
/// another test, then one that names it with no reason, then a
/// `Known-Finding` trailer whose value opens with the test's id.
///
/// Expected behavior:
/// - for each kind, the trailer that names the test with a reason leaves no
///   finding;
/// - for each kind, each of the three others leaves the one finding, at the
///   test's line;
/// - the trailer with no reason is told as such.
#[test]
fn a_trailer_answers_for_each_kind_when_it_names_the_test_with_a_reason() {
    let kinds = [
        (Weakening::Removed, 1),
        (Weakening::Skipped("#[ignore]".to_owned()), 7),
        (
            Weakening::Loosened {
                before: 2,
                after: 1,
            },
            7,
        ),
        (
            Weakening::Undeclared {
                name: "tests".to_owned(),
                parent: "lib.rs".to_owned(),
            },
            7,
        ),
    ];

    for (how, line) in kinds {
        let weakened = [Weakened {
            test: "tests::one".to_owned(),
            line,
            how,
        }];
        let found = |key: &str, value: &str| findings("a b.rs", &weakened, &[trailer(key, value)]);
        let lines = |key: &str, value: &str| -> Vec<u32> {
            found(key, value).iter().map(|found| found.line).collect()
        };

        assert_eq!(lines("Test-Change", "a b.rs::tests::one moved"), [0_u32; 0]);
        assert_eq!(lines("Test-Change", "a b.rs::tests::other moved"), [line]);
        assert_eq!(lines("Known-Finding", "a b.rs::tests::one moved"), [line]);
        assert_eq!(lines("Test-Change", "a b.rs::tests::one"), [line]);
        assert!(
            found("Test-Change", "a b.rs::tests::one")
                .iter()
                .all(|found| found
                    .message
                    .ends_with(", and the `Test-Change` trailer that names it gives no reason."))
        );
    }
}

/// A `mod` line that the change removes or puts under a skip is found, and
/// one that it keeps or frees is not.
///
/// Scenario: the base declares `kept`, `gone`, `off` under no skip, `freed`
/// under `#[cfg(unix)]`, and `deep` inside a `mod` with a body; the change
/// keeps the first, drops the second, puts the third under `#[cfg(any())]`,
/// takes the skip from the fourth, and drops the fifth.
///
/// Expected behavior:
/// - `gone` is undeclared, and `off` is declared off by its skip, each with
///   the declaring file;
/// - `kept` and `freed` are not found, and `deep` is not followed.
#[test]
fn a_mod_line_removed_or_put_under_a_skip_is_found() {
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
            deep,
        ],
    };
    let head = Facts {
        tests: Vec::new(),
        declared: vec![
            declared("kept", &[]),
            declared("off", &["#[cfg(any())]"]),
            declared("freed", &[]),
        ],
    };

    let found: Vec<(String, Weakening)> = unhooked("src/lib.rs", &base, &head)
        .into_iter()
        .map(|(declared, how)| (declared.name, how))
        .collect();

    assert_eq!(
        found,
        [
            (
                "gone".to_owned(),
                Weakening::Undeclared {
                    name: "gone".to_owned(),
                    parent: "src/lib.rs".to_owned()
                }
            ),
            (
                "off".to_owned(),
                Weakening::DeclaredOff {
                    name: "off".to_owned(),
                    parent: "src/lib.rs".to_owned(),
                    skip: "#[cfg(any())]".to_owned()
                }
            ),
        ]
    );
}

/// The file of a declared `mod` is looked for where Rust looks for it.
///
/// Scenario: `mod tests;` declared in `a/lib.rs`, in `a/mod.rs`, in
/// `a/b.rs`, in a file at the root, and with `#[path = "../x/t.rs"]` in
/// `a/b.rs`.
///
/// Expected behavior:
/// - from `lib.rs` and `mod.rs`: beside the file, `tests.rs` then
///   `tests/mod.rs`;
/// - from `a/b.rs`: in `a/b/` first, then beside the file;
/// - from a file at the root: in the folder of its name, then at the root;
/// - with a path: that one file, from the declaring file's folder.
#[test]
fn the_file_of_a_declared_mod_is_looked_for_where_rust_looks_for_it() {
    let tests = declared("tests", &[]);
    let pathed = Declared {
        path: Some("../x/t.rs".to_owned()),
        ..declared("tests", &[])
    };
    let beside = vec!["a/tests.rs".to_owned(), "a/tests/mod.rs".to_owned()];

    assert_eq!(
        candidates("a/lib.rs", &tests),
        std::slice::from_ref(&beside)
    );
    assert_eq!(
        candidates("a/mod.rs", &tests),
        std::slice::from_ref(&beside)
    );
    assert_eq!(
        candidates("a/b.rs", &tests),
        [
            vec!["a/b/tests.rs".to_owned(), "a/b/tests/mod.rs".to_owned()],
            beside
        ]
    );
    assert_eq!(
        candidates("b.rs", &tests),
        [
            vec!["b/tests.rs".to_owned(), "b/tests/mod.rs".to_owned()],
            vec!["tests.rs".to_owned(), "tests/mod.rs".to_owned()]
        ]
    );
    assert_eq!(candidates("a/b.rs", &pathed), [vec!["x/t.rs".to_owned()]]);
}
