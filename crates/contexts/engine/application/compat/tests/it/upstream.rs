// SPDX-License-Identifier: MIT OR Apache-2.0
//! The contracts of import-linter's own tests, each checked on the graph that its test builds, held to what import-linter 2.15 answered of it.

use super::cases::{differs, read};

/// Returns how each case of the file `upstream` of import-linter's tests
/// differs from what import-linter 2.15 answered, an empty list where none
/// does, and how many cases it holds.
fn differing(upstream: &str) -> (Vec<String>, usize) {
    let recorded = read(include_str!("../upstream/contracts.cases"));
    let cases: Vec<_> = recorded
        .cases
        .iter()
        .filter(|case| case.name.starts_with(&format!("{upstream} ")))
        .collect();
    let count = cases.len();
    let differing = cases
        .into_iter()
        .filter_map(|case| differs(case, &recorded.graphs))
        .collect();
    (differing, count)
}

/// Each `forbidden` contract that import-linter's tests check is judged as import-linter 2.15 judged it.
///
/// Scenario: each case recorded from `tests/unit/contracts/test_forbidden.py` run on import-linter 2.15: its graph, its contract and import-linter's answer; the contract written as an INI file, read, and checked on the graph built from the case.
///
/// Expected behavior:
/// - each case is kept, broken or not judged where import-linter kept it, broke it or refused it;
/// - a broken case is broken by the same pairs, importer and imported, and leaves out as many ignored imports.
#[test]
fn each_forbidden_contract_of_import_linter_s_tests_is_judged_as_it_judged_it() {
    let (differing, count) = differing("tests/unit/contracts/test_forbidden.py");

    assert!(count > 0);
    assert_eq!(differing, Vec::<String>::new());
}

/// Each `layers` contract that import-linter's tests check is judged as import-linter 2.15 judged it.
///
/// Scenario: each case recorded from `tests/unit/contracts/test_layers.py` run on import-linter 2.15, written as an INI file, read, and checked on the graph built from the case.
///
/// Expected behavior:
/// - each case is kept, broken or not judged where import-linter kept it, broke it or refused it, an exhaustive one among them;
/// - a broken case is broken by the same pairs of layers, and leaves out as many ignored imports;
/// - an exhaustive case leaves the same children of its containers undeclared, none where import-linter left none.
#[test]
fn each_layers_contract_of_import_linter_s_tests_is_judged_as_it_judged_it() {
    let (differing, count) = differing("tests/unit/contracts/test_layers.py");

    assert!(count > 0);
    assert_eq!(differing, Vec::<String>::new());
}

/// Each `independence` contract that import-linter's tests check is judged as import-linter 2.15 judged it.
///
/// Scenario: each case recorded from `tests/unit/contracts/test_independence.py` run on import-linter 2.15, written as an INI file, read, and checked on the graph built from the case.
///
/// Expected behavior:
/// - each case is kept, broken or not judged where import-linter kept it, broke it or refused it;
/// - a broken case is broken by the same pairs, and leaves out as many ignored imports.
#[test]
fn each_independence_contract_of_import_linter_s_tests_is_judged_as_it_judged_it() {
    let (differing, count) = differing("tests/unit/contracts/test_independence.py");

    assert!(count > 0);
    assert_eq!(differing, Vec::<String>::new());
}

/// Each `protected` contract that import-linter's tests check is judged as import-linter 2.15 judged it, save two whose graph no tree gives.
///
/// Scenario: each case recorded from `tests/unit/contracts/test_protected.py` run on import-linter 2.15, written as an INI file, read, and checked on the graph built from the case. Two cases of `test_protect_external_package`, `#3` and `#4`, protect the external package `django`, which their test adds to the graph and no module imports: grimp adds an external package only for an import, and the graph holds one only so, so that on a tree no module's import of it leaves it not present, and 2.15 then refuses the contract.
///
/// Expected behavior:
/// - each other case is kept, broken or not judged where import-linter kept it, broke it or refused it;
/// - a broken case is broken by the same importers of the same protected modules, and leaves out as many ignored imports;
/// - the two cases are not judged, in 2.15's words: `"django" not present in the graph.`
#[test]
fn each_protected_contract_of_import_linter_s_tests_is_judged_as_it_judged_it() {
    let (differing, count) = differing("tests/unit/contracts/test_protected.py");
    let named = |at: u8| {
        format!(
            "tests/unit/contracts/test_protected.py TestProtectedContract::test_protect_external_package #{at}: import-linter kept {{}} [] Some(0) {{}}, compat invalid {{}} [] 0 {{}} NotJudged(\"\\\"django\\\" not present in the graph.\")"
        )
    };

    assert!(count > 0);
    assert_eq!(differing, [named(3), named(4)]);
}

/// Each `acyclic_siblings` contract that import-linter's tests check is judged as import-linter 2.15 judged it on grimp 3.20.
///
/// Scenario: each case recorded from `tests/unit/contracts/test_acyclic_siblings.py` run on import-linter 2.15, written as an INI file, read, and checked on the graph built from the case.
///
/// Expected behavior:
/// - each case is kept, broken or not judged where import-linter kept it, broke it or refused it;
/// - a broken case nominates the same pairs of children in the same packages, each with as many imports, each once, as a list in the order of import-linter's report: by package, then by importing child and imported child.
#[test]
fn each_acyclic_siblings_contract_of_import_linter_s_tests_is_judged_as_it_judged_it() {
    let (differing, count) = differing("tests/unit/contracts/test_acyclic_siblings.py");

    assert!(count > 0);
    assert_eq!(differing, Vec::<String>::new());
}
