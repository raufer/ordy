// SPDX-License-Identifier: MIT OR Apache-2.0
use std::path::Path;

use super::named::Held;
use super::{Gone, Listed, Lost, compare, findings, read, run};
use crate::known::branch::Trailer;

/// A test of the binary `binary`, of a crate in `folder`, that the runner
/// runs, or keeps out for `kept_out`.
fn listed(binary: &str, name: &str, folder: &str, kept_out: Option<&str>) -> Listed {
    Listed {
        binary: binary.to_owned(),
        name: name.to_owned(),
        folder: folder.to_owned(),
        kept_out: kept_out.map(str::to_owned),
    }
}

/// A test of the tool's own binary of unit tests, at the base's checkout.
fn base(name: &str, kept_out: Option<&str>) -> Listed {
    listed("xtask", name, "/base/tools/xtask", kept_out)
}

/// The same test in the change's checkout.
fn head(name: &str, kept_out: Option<&str>) -> Listed {
    listed("xtask", name, "/r/tools/xtask", kept_out)
}

/// The test `ci::plan::tests::a_job_is_due` of the tool, gone from the
/// change's list.
fn gone() -> Lost {
    Lost {
        binary: "xtask".to_owned(),
        name: "ci::plan::tests::a_job_is_due".to_owned(),
        folder: "tools/xtask".to_owned(),
        how: Gone::Removed,
    }
}

/// A trailer of a commit.
fn trailer(key: &str, value: &str) -> Trailer {
    Trailer {
        key: key.to_owned(),
        value: value.to_owned(),
    }
}

/// The runner's list is read as each test of each binary, with why the
/// runner keeps a test out of its run.
///
/// Scenario: a list of two binaries, given with the later one first: the
/// unit tests of a crate, with one test that runs, one that is ignored and
/// one that a filter keeps out with no reason given; and an integration
/// test binary with one test that runs.
///
/// Expected behavior:
/// - the four tests are read, by binary and then by name;
/// - each carries its binary's `cwd` as its folder;
/// - a test that matches runs, an ignored one is kept out for `ignored`,
///   and one with no reason is kept out for its status, `mismatch`;
/// - two of the four run.
#[test]
fn a_list_is_read_as_each_test_of_each_binary_with_why_it_is_kept_out() {
    let text = r#"{"rust-suites":{
        "importa-facts::reads":{"cwd":"/r/crates/facts","testcases":{
            "four_reads":{"ignored":false,"filter-match":{"status":"matches"}}}},
        "importa-facts":{"cwd":"/r/crates/facts","testcases":{
            "tests::two_is_ignored":{"ignored":true,"filter-match":{"status":"mismatch","reason":"ignored"}},
            "tests::three_is_filtered":{"ignored":false,"filter-match":{"status":"mismatch"}},
            "tests::one_holds":{"ignored":false,"filter-match":{"status":"matches"}}}}}}"#;

    let tests = read(text);

    let facts = |binary, name, kept_out| listed(binary, name, "/r/crates/facts", kept_out);
    assert_eq!(
        tests,
        Ok(vec![
            facts("importa-facts", "tests::one_holds", None),
            facts(
                "importa-facts",
                "tests::three_is_filtered",
                Some("mismatch")
            ),
            facts("importa-facts", "tests::two_is_ignored", Some("ignored")),
            facts("importa-facts::reads", "four_reads", None),
        ])
    );
    assert_eq!(tests.as_deref().map(run), Ok(2));
}

/// A text that is not the runner's list is refused whole, with what it
/// lacks.
///
/// Scenario: in turn, a text that is no JSON; an object with no
/// `rust-suites`; a `rust-suites` that is a list; a binary with no `cwd`; a
/// binary with no `testcases`; and a test with no `filter-match`, beside a
/// test that has one.
///
/// Expected behavior:
/// - a text that is no JSON is refused as such;
/// - each of the others is refused in a sentence that names what is
///   missing, and the binary or the test that lacks it;
/// - the list with one test that cannot be read gives no test at all.
#[test]
fn a_text_that_is_not_the_runner_s_list_is_refused_with_what_it_lacks() {
    assert!(read("no list").is_err_and(|why| why.starts_with("It is not JSON (")));
    for unlisted in ["{}", r#"{"rust-suites":[]}"#] {
        assert_eq!(
            read(unlisted),
            Err("It holds no object `rust-suites`.".to_owned()),
            "{unlisted}"
        );
    }
    assert_eq!(
        read(r#"{"rust-suites":{"xtask":{"testcases":{}}}}"#),
        Err("The binary `xtask` states no `cwd`.".to_owned())
    );
    assert_eq!(
        read(r#"{"rust-suites":{"xtask":{"cwd":"/r/tools/xtask"}}}"#),
        Err("The binary `xtask` holds no object `testcases`.".to_owned())
    );
    assert_eq!(
        read(
            r#"{"rust-suites":{"xtask":{"cwd":"/r/tools/xtask","testcases":{
                "a::holds":{"filter-match":{"status":"matches"}},
                "b::holds":{"ignored":false}}}}}"#
        ),
        Err("The test `b::holds` of `xtask` states no `filter-match`.".to_owned())
    );
}

/// A test that the base runs and the change does not hold, or does not run,
/// is lost, and no other.
///
/// Scenario: the base's list holds five tests of the tool, of which the
/// runner runs four and ignores one, and one test of another binary. The
/// change's list keeps the first, lacks the second, ignores the third,
/// lacks the one that the base ignored, holds the fifth under another `mod`
/// path, holds the other binary's test under another binary, and holds one
/// test more.
///
/// Expected behavior:
/// - exactly four are lost, by binary and name: the one whose `mod` path
///   changed, the one newly ignored, with the runner's reason, the one
///   removed, and the one whose binary is renamed;
/// - each is in its crate's folder from the root of the base's checkout;
/// - the test that stays, the one that the base did not run, and the names
///   that the change adds are none of them.
#[test]
fn a_test_that_the_base_runs_and_the_change_does_not_is_lost_and_no_other() {
    let before = [
        base("ci::plan::tests::stays", None),
        base("ci::plan::tests::removed", None),
        base("ci::plan::tests::newly_ignored", None),
        base("ci::plan::tests::ignored_at_the_base", Some("ignored")),
        base("ci::plan::tests::moved", None),
        listed("xtask::verify", "ci::plan::kept", "/base/tools/xtask", None),
    ];
    let after = [
        head("ci::plan::tests::stays", None),
        head("ci::plan::tests::newly_ignored", Some("ignored")),
        head("ci::plan::due::tests::moved", None),
        listed("xtask::checks", "ci::plan::kept", "/r/tools/xtask", None),
        head("ci::plan::tests::added", None),
    ];

    let lost = compare(&before, &after, Path::new("/base"));

    let tool = |binary: &str, name: &str, how| Lost {
        binary: binary.to_owned(),
        name: name.to_owned(),
        folder: "tools/xtask".to_owned(),
        how,
    };
    assert_eq!(
        lost,
        [
            tool("xtask", "ci::plan::tests::moved", Gone::Removed),
            tool(
                "xtask",
                "ci::plan::tests::newly_ignored",
                Gone::KeptOut("ignored".to_owned())
            ),
            tool("xtask", "ci::plan::tests::removed", Gone::Removed),
            tool("xtask::verify", "ci::plan::kept", Gone::Removed),
        ]
    );
}

/// A crate's folder is told from the root of the base's checkout.
///
/// Scenario: one test is lost from a crate at the root of the base's
/// checkout, one from a crate under it, and one whose binary states a
/// folder outside it.
///
/// Expected behavior:
/// - the crate at the root has an empty folder;
/// - the crate under it has its folder from the root;
/// - a folder outside the checkout is kept as the runner printed it.
#[test]
fn a_crate_s_folder_is_told_from_the_root_of_the_base_s_checkout() {
    let before = [
        listed("a", "holds", "/base", None),
        listed("b", "holds", "/base/crates/formats", None),
        listed("c", "holds", "/elsewhere/crate", None),
    ];

    let lost = compare(&before, &[], Path::new("/base"));

    let folders: Vec<&str> = lost.iter().map(|lost| lost.folder.as_str()).collect();
    assert_eq!(folders, ["", "crates/formats", "/elsewhere/crate"]);
}

/// A lost test that no trailer admits is a finding of `TEST-016` at its
/// crate's manifest, which says what its trailer lacks, and one that a
/// trailer admits is none.
///
/// Scenario: five tests are lost. One of the tool has no trailer. One of a
/// crate at the root, newly ignored, has a trailer with no reason. One of
/// the tool has a trailer whose end of a name two tests that the base runs
/// in the tool end with. One of the tool has a trailer whose path is no
/// file of the base. And one of the tool has a trailer that names it alone,
/// by a file of the base, with a reason.
///
/// Expected behavior:
/// - the findings are exactly the four below, each `TEST-016` at line 1 of
///   its crate's manifest, and each says what is lacking: no trailer; no
///   reason, with the runner's reason for not running the test; an end of a
///   name that two tests end with; a path that is no file of the base;
/// - each fix gives the trailer's form, where the file is looked for, and
///   the test's whole name, its binary first, which an end is taken of;
/// - the admitted test has no finding.
#[test]
fn a_lost_test_that_no_trailer_admits_is_test_016_and_says_what_its_trailer_lacks() {
    let tool = |name: &str| Lost {
        name: name.to_owned(),
        ..gone()
    };
    let ignored = Lost {
        binary: "probe::reads".to_owned(),
        name: "four_reads".to_owned(),
        folder: String::new(),
        how: Gone::KeptOut("ignored".to_owned()),
    };
    let lost = [
        gone(),
        ignored,
        tool("first::tests::same_name"),
        tool("ci::plan::tests::moved"),
        tool("ci::plan::tests::another"),
    ];
    let file = "tools/xtask/src/ci/plan/tests.rs";
    let trailers = [
        trailer("Test-Change", "tests/reads.rs::four_reads"),
        trailer("Test-Change", &format!("{file}::same_name it went")),
        trailer(
            "Test-Change",
            "tools/xtask/src/gone.rs::moved it went with its file",
        ),
        trailer(
            "Test-Change",
            &format!("{file}::another the plan gained a job"),
        ),
    ];
    let ran = |folder: &str, whole: &str| (folder.to_owned(), whole.to_owned());
    let held = Held {
        ran: vec![
            ran("tools/xtask", "xtask::ci::plan::tests::a_job_is_due"),
            ran("", "probe::reads::four_reads"),
            ran("tools/xtask", "xtask::first::tests::same_name"),
            ran("tools/xtask", "xtask::second::tests::same_name"),
            ran("tools/xtask", "xtask::ci::plan::tests::moved"),
            ran("tools/xtask", "xtask::ci::plan::tests::another"),
        ],
        files: [file, "tests/reads.rs"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
    };

    let found: Vec<String> = findings(&lost, &trailers, &held)
        .iter()
        .map(ToString::to_string)
        .collect();

    assert_eq!(
        found,
        [
            "[TEST-016] tools/xtask/Cargo.toml:1: The runner runs the test `ci::plan::tests::a_job_is_due` of `xtask` at the base, and its list of the change does not hold it, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test running, or add the trailer `Test-Change: <path>::<test> <reason>` to a commit of the branch: `<path>` is the file under `tools/xtask/` that held the test at the base, and `<test>` an end of `xtask::ci::plan::tests::a_job_is_due`, from a `::` on, that no other test of the crate ends with.",
            "[TEST-016] Cargo.toml:1: The runner runs the test `four_reads` of `probe::reads` at the base, and in the change it lists it and does not run it (`ignored`), and the `Test-Change` trailer that names it gives no reason. — fix: Keep the test running, or add the trailer `Test-Change: <path>::<test> <reason>` to a commit of the branch: `<path>` is the file under the crate at the root that held the test at the base, and `<test>` an end of `probe::reads::four_reads`, from a `::` on, that no other test of the crate ends with.",
            "[TEST-016] tools/xtask/Cargo.toml:1: The runner runs the test `first::tests::same_name` of `xtask` at the base, and its list of the change does not hold it, and the `Test-Change` trailer for `same_name` names none: 2 tests that the base runs in this crate end so. — fix: Keep the test running, or add the trailer `Test-Change: <path>::<test> <reason>` to a commit of the branch: `<path>` is the file under `tools/xtask/` that held the test at the base, and `<test>` an end of `xtask::first::tests::same_name`, from a `::` on, that no other test of the crate ends with.",
            "[TEST-016] tools/xtask/Cargo.toml:1: The runner runs the test `ci::plan::tests::moved` of `xtask` at the base, and its list of the change does not hold it, and the `Test-Change` trailer that names it gives the path `tools/xtask/src/gone.rs`, which is no file that the base holds under `tools/xtask/`. — fix: Keep the test running, or add the trailer `Test-Change: <path>::<test> <reason>` to a commit of the branch: `<path>` is the file under `tools/xtask/` that held the test at the base, and `<test>` an end of `xtask::ci::plan::tests::moved`, from a `::` on, that no other test of the crate ends with.",
        ]
    );
}
