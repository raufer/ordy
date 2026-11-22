// SPDX-License-Identifier: MIT OR Apache-2.0
//! `STRUCT-005` over the samples of `cases/source/roots.txt`: two roots that
//! hold code, a root of tests that holds a test, a root that is navigation
//! alone, a file that declares its parts beside it, and a program's `main`.
//! What the real ast-grep printed for them, with the stage's rules, is read
//! here and held to what the lint says.

use xtask::finding::Finding;
use xtask::stages::source::root;
use xtask::syntax::found::read;

/// What every finding of the lint says happened.
const HOLDS: &str = "The root holds an item here that is neither doc text, a `mod` line nor a re-export: a `lib.rs` or a `mod.rs` holds those alone, so that a reader finds the way there and the work in the files it names.";

/// The findings of the lint for one sample of the case, as `(line, message)`.
fn found(name: &str) -> Vec<(u32, String)> {
    let case = include_str!("../cases/source/roots.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed).remove(name).unwrap_or_default();
    root::findings(name, &matches)
        .into_iter()
        .map(|finding| (finding.line, finding.message))
        .collect()
}

/// Returns whether ast-grep answered for the sample `name`: the rule
/// `rust-file` matched its root, so that a sample with no finding was read.
fn answered(name: &str) -> bool {
    let case = include_str!("../cases/source/roots.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    read(printed).contains_key(name)
}

/// Each item of a folder's root that is no navigation is one finding, at its
/// line.
///
/// Scenario: ast-grep's matches over `root/planted/mod.rs`, which holds its
/// doc, two `mod` lines and a `pub use`, then a `use` that is no re-export,
/// a function, a struct, an `impl`, a `const` and a test module with a body.
///
/// Expected behavior:
/// - six findings, at lines 9, 11, 13, 15, 17 and 20: the `use`, the
///   function, the struct, the `impl`, the `const` and the test module's
///   `mod` line, each with the lint's one message;
/// - the doc, the `mod` lines and the `pub use` are no finding.
#[test]
fn each_item_of_a_root_that_is_no_navigation_is_a_finding_at_its_line() {
    let lines: Vec<(u32, String)> = [9, 11, 13, 15, 17, 20]
        .into_iter()
        .map(|line| (line, HOLDS.to_owned()))
        .collect();

    assert_eq!(found("root/planted/mod.rs"), lines);
}

/// Every other kind of item, an inner attribute that is no `doc` among them,
/// is a finding in a crate's `lib.rs`.
///
/// Scenario: ast-grep's matches over `root/crate/src/lib.rs`, which holds
/// an inner `expect` and an inner `cfg_attr` that gives `doc`, a `mod`
/// line, then a `pub(self) use`, an enum, a trait, a `static`, a type, a
/// union, a `macro_rules!`, a call of that macro, an `extern crate`, an
/// `extern` block and a `pub(crate)` function.
///
/// Expected behavior:
/// - thirteen findings, at lines 4, 5, 9, 10, 13, 14, 15, 16, 19, 22, 23,
///   24 and 25, one for each of those items, each with the lint's one
///   message;
/// - the `mod` line is no finding.
#[test]
fn every_other_kind_of_item_is_a_finding_in_a_crate_s_root() {
    let lines: Vec<(u32, String)> = [4, 5, 9, 10, 13, 14, 15, 16, 19, 22, 23, 24, 25]
        .into_iter()
        .map(|line| (line, HOLDS.to_owned()))
        .collect();

    assert_eq!(found("root/crate/src/lib.rs"), lines);
}

/// A root of a folder of tests is judged as any root: its helper and its
/// test are each a finding.
///
/// Scenario: ast-grep's matches over `root/tests/mod.rs`, which holds its
/// doc, a `mod` line, a helper and a test under `#[test]`.
///
/// Expected behavior:
/// - two findings, at line 7, the helper, and at line 12, the test's
///   function below its attribute, each with the lint's one message.
#[test]
fn a_root_of_tests_holds_no_test_and_no_helper() {
    assert_eq!(
        found("root/tests/mod.rs"),
        [(7, HOLDS.to_owned()), (12, HOLDS.to_owned())]
    );
}

/// Doc text, comments, `mod` lines and re-exports of every visibility are
/// no finding.
///
/// Scenario: ast-grep's matches over `root/honest/mod.rs`, which holds its
/// `//!` doc, an inner `doc` attribute and one in its raw spelling, a
/// comment of a block, `mod` lines with a doc and with an attribute, a
/// `pub(crate) mod`, `#[cfg(test)] mod tests;`, and a `use` under `pub`,
/// `pub(crate)`, `pub(super)` and `pub(in …)`, and a glob under `pub`.
///
/// Expected behavior:
/// - ast-grep answered for the sample;
/// - the lint finds nothing in it.
#[test]
fn doc_text_mod_lines_and_re_exports_are_no_finding() {
    assert!(answered("root/honest/mod.rs"));

    assert_eq!(found("root/honest/mod.rs"), []);
}

/// A file that is no `lib.rs` and no `mod.rs` holds code with no finding,
/// whether it declares its parts beside it or is a program's `main.rs`.
///
/// Scenario: ast-grep's matches over `root/planted.rs`, which declares a
/// part and holds a function and a struct, and over
/// `root/program/main.rs`, which declares a part and holds `main`.
///
/// Expected behavior:
/// - ast-grep answered for both samples;
/// - the lint finds nothing in either.
#[test]
fn a_file_that_is_no_lib_rs_or_mod_rs_holds_code_with_no_finding() {
    assert!(answered("root/planted.rs"));
    assert!(answered("root/program/main.rs"));

    assert_eq!(found("root/planted.rs"), []);
    assert_eq!(found("root/program/main.rs"), []);
}

/// A finding of the lint prints as one line, with what to do.
///
/// Scenario: the first finding of `root/planted/mod.rs`, the `use` that is
/// no re-export, as `verify` prints it.
///
/// Expected behavior:
/// - the line names the lint, the file and line 9, what happened and the
///   fix, whole.
#[test]
fn a_finding_of_a_root_prints_as_one_line_with_its_fix() {
    let case = include_str!("../cases/source/roots.txt");
    let (_, scan) = case.split_once("=== $ ast-grep scan").unwrap_or_default();
    let (_, printed) = scan.split_once('\n').unwrap_or_default();
    let matches = read(printed)
        .remove("root/planted/mod.rs")
        .unwrap_or_default();
    let first: Vec<String> = root::findings("root/planted/mod.rs", &matches)
        .iter()
        .take(1)
        .map(Finding::to_string)
        .collect();

    assert_eq!(
        first,
        [
            "[STRUCT-005] root/planted/mod.rs:9: The root holds an item here that is neither doc text, a `mod` line nor a re-export: a `lib.rs` or a `mod.rs` holds those alone, so that a reader finds the way there and the work in the files it names. — fix: Move the item into a file of the folder named for what it holds, declared by a `mod` line here, and re-export it with `pub use` or `pub(crate) use` where the crate takes it by this path; a test module goes to the folder's `tests.rs`, declared by `#[cfg(test)] mod tests;`."
        ]
    );
}

/// The samples were read with the rules that the stage sends, to the byte.
///
/// Scenario: the command line that the case records for ast-grep, and the
/// stage's own list of rules, joined as the reader joins them.
///
/// Expected behavior:
/// - the recorded command line holds the stage's rules whole, the rule of
///   a root among them: a rule that changes, joins or leaves the list
///   changes a recorded byte.
#[test]
fn the_roots_were_read_with_the_rules_that_the_stage_sends() {
    let case = include_str!("../cases/source/roots.txt");
    let rules = xtask::syntax::set(&xtask::stages::source::RULES).replace('\n', "\\n");

    assert!(case.contains(&format!(" --inline-rules {rules} --json=stream -- ")));
}
