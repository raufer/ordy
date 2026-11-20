// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the weakened-test judgment, on facts written by hand.

use super::{Weakened, Weakening, compare, findings, holds_tests};
use crate::known::branch::Trailer;
use crate::known::declared::{Taken, Unhooked};
use crate::known::facts::Test;

fn test(name: &str, line: u32, oracles: usize) -> Test {
    Test {
        name: name.to_owned(),
        line,
        oracles,
        skips: Vec::new(),
        guards: Vec::new(),
    }
}

fn guarded(name: &str, oracles: usize, guards: &[&str]) -> Test {
    Test {
        guards: guards.iter().map(|guard| (*guard).to_owned()).collect(),
        ..test(name, 3, oracles)
    }
}

fn skipped(name: &str, line: u32, oracles: usize, skip: &str) -> Test {
    Test {
        skips: vec![skip.to_owned()],
        ..test(name, line, oracles)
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

/// An oracle put under a guard is found, and one freed of its guard, or
/// added under one, is not.
///
/// Scenario: a test of two oracles, compared with itself after each of
/// these: one oracle put under `#[cfg(any())]`; one oracle removed and the
/// other put under the guard; a third oracle added under a guard. Then a
/// test whose one guarded oracle, of two, changes its guard, keeps it,
/// loses it, and loses it while a third is added under another; and a test
/// of three, two under one guard, of which one moves to another guard.
///
/// Expected behavior:
/// - an oracle put under a guard is found, by the guard's text, and so is
///   one whose guard changes, by its text in the change;
/// - a removed oracle is told as fewer oracles, and not as a guard too;
/// - an oracle added under a guard, one that keeps its guard and one that
///   loses it are no finding, nor both of the last at once: the counts
///   cannot tell that from a guard that changes beside an added oracle.
#[test]
fn an_oracle_put_under_a_guard_is_found_and_one_freed_or_added_under_one_is_not() {
    let (any, unix, windows) = ("#[cfg(any())]", "#[cfg(unix)]", "#[cfg(windows)]");
    let hows = |was: Test, now: Test| -> Vec<Weakening> {
        compare(&[was], &[now])
            .into_iter()
            .map(|found| found.how)
            .collect()
    };
    let put = |guard: &str| [Weakening::Guarded(guard.to_owned())];

    assert_eq!(hows(test("t", 3, 2), guarded("t", 2, &[any])), put(any));
    assert_eq!(
        hows(test("t", 3, 2), guarded("t", 1, &[any])),
        [Weakening::Loosened {
            before: 2,
            after: 1
        }]
    );
    assert_eq!(hows(test("t", 3, 2), guarded("t", 3, &[unix])), []);
    assert_eq!(
        hows(guarded("t", 2, &[unix]), guarded("t", 2, &[any])),
        put(any)
    );
    assert_eq!(hows(guarded("t", 2, &[unix]), guarded("t", 2, &[unix])), []);
    assert_eq!(hows(guarded("t", 2, &[unix]), test("t", 3, 2)), []);
    assert_eq!(hows(guarded("t", 2, &[unix]), guarded("t", 3, &[any])), []);
    assert_eq!(
        hows(
            guarded("t", 3, &[unix, unix]),
            guarded("t", 3, &[unix, windows])
        ),
        put(windows)
    );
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
            Weakening::Unhooked(Unhooked {
                name: "tests".to_owned(),
                parent: "lib.rs".to_owned(),
                how: Taken::Removed,
            }),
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

/// A finding says how a test promises less, for each way.
///
/// Scenario: one test of `a.rs`, in turn removed, put under a skip, left
/// with fewer oracles, left with an oracle under a guard, and left with a
/// `mod` line that the change removes,
/// that goes with its deleted file, and that the change puts under a skip;
/// no trailer.
///
/// Expected behavior:
/// - each finding says what the change did, in its own words, and that no
///   trailer names the test;
/// - a test whose `mod` line is taken away, or skipped, "may not be
///   compiled": the finding does not say more than was read.
#[test]
fn a_finding_says_how_a_test_promises_less_for_each_way() {
    let line = |how: Taken| {
        Weakening::Unhooked(Unhooked {
            name: "tests".to_owned(),
            parent: "src/lib.rs".to_owned(),
            how,
        })
    };
    let said = |how: Weakening| -> String {
        let weakened = [Weakened {
            test: "one".to_owned(),
            line: 3,
            how,
        }];
        findings("a.rs", &weakened, &[])
            .first()
            .map_or_else(String::new, |found| found.message.clone())
    };
    let unnamed = ", and no commit of the branch carries a `Test-Change` trailer that names it.";

    assert_eq!(
        said(Weakening::Removed),
        format!("The change removes the test `one`, which the base holds{unnamed}")
    );
    assert_eq!(
        said(Weakening::Skipped("#[ignore]".to_owned())),
        format!("The change puts the test `one` under `#[ignore]`, so it may not run{unnamed}")
    );
    assert_eq!(
        said(Weakening::Loosened {
            before: 2,
            after: 1
        }),
        format!("The test `one` holds 1 oracle(s) where the base holds 2{unnamed}")
    );
    assert_eq!(
        said(Weakening::Guarded("#[cfg(any())]".to_owned())),
        format!(
            "The change puts an oracle of the test `one` under `#[cfg(any())]`, so it may not run{unnamed}"
        )
    );
    assert_eq!(
        said(line(Taken::Removed)),
        format!(
            "The change removes `mod tests;` from `src/lib.rs`, so the test `one` of this file may not be compiled{unnamed}"
        )
    );
    assert_eq!(
        said(line(Taken::Deleted)),
        format!(
            "The change deletes `src/lib.rs`, which declares `mod tests;`, so the test `one` of this file may not be compiled{unnamed}"
        )
    );
    assert_eq!(
        said(line(Taken::Skipped("#[cfg(any())]".to_owned()))),
        format!(
            "The change puts `mod tests;` under `#[cfg(any())]` in `src/lib.rs`, so the test `one` of this file may not be compiled{unnamed}"
        )
    );
}
