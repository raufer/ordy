// SPDX-License-Identifier: MIT OR Apache-2.0
//! The runner's lists of tests, compared through `cargo xtask listed` on
//! the fake machine: what it says of two lists that agree, the lists it
//! cannot judge, and the command lines it refuses. The comparison itself,
//! and what a trailer names, are in `src/ci/listed/tests.rs`; each way a
//! test goes, recorded from real runs, is in `listed/`.

mod recorded;
mod said;

use xtask::finding::Exit;

use super::ask;
use super::scripts::{
    LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_AT_THE_BASE,
    LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_IN_THE_CHANGE,
};
use crate::fake::{Fake, exits, run};

/// The base of the pull request, as the event names it.
const BASE: &str = "0123456789abcdef0123456789abcdef01234567";

/// The runner's list of the tool's unit tests at the base's checkout, `/b`:
/// two tests that run, and two that are ignored, one of them with a name
/// that ends as the first one's does.
const BEFORE: &str = r#"{"rust-suites":{"xtask":{"cwd":"/b/tools/xtask","testcases":{
    "ci::other::tests::a_job_is_due":{"filter-match":{"status":"mismatch","reason":"ignored"}},
    "ci::plan::tests::a_job_is_due":{"filter-match":{"status":"matches"}},
    "ci::plan::tests::stage_names_a_run":{"filter-match":{"status":"matches"}},
    "ci::plan::tests::waits":{"filter-match":{"status":"mismatch","reason":"ignored"}}}}}}"#;

/// The same list in the change's checkout, `/r`, with one test more.
const AFTER: &str = r#"{"rust-suites":{"xtask":{"cwd":"/r/tools/xtask","testcases":{
    "ci::plan::tests::a_job_is_due":{"filter-match":{"status":"matches"}},
    "ci::plan::tests::a_job_is_never_due":{"filter-match":{"status":"matches"}},
    "ci::plan::tests::stage_names_a_run":{"filter-match":{"status":"matches"}},
    "ci::plan::tests::waits":{"filter-match":{"status":"mismatch","reason":"ignored"}}}}}}"#;

/// The change's list with the test `a_job_is_due` gone.
const WITHOUT: &str = r#"{"rust-suites":{"xtask":{"cwd":"/r/tools/xtask","testcases":{
    "ci::plan::tests::stage_names_a_run":{"filter-match":{"status":"matches"}}}}}}"#;

/// The words of `listed` over the two files of `/lists`.
const ASKED: [&str; 9] = [
    "listed",
    "--base",
    BASE,
    "--base-tree",
    "/b",
    "--before",
    "/lists/before.json",
    "--after",
    "/lists/after.json",
];

/// A machine inside a git repository whose change against [`BASE`] is one
/// file of the tool, with `before` and `after` as the two lists.
fn machine(before: &str, after: &str) -> Fake {
    Fake::clean()
        .in_git("M\0tools/xtask/src/ci/plan/tests.rs\0", "")
        .answering(&format!("quiet {BASE}"), exits(0, &format!("{BASE}\n")))
        .with_file("/lists/before.json", before)
        .with_file("/lists/after.json", after)
}

/// Two lists in which every test that the base runs is still run are clean,
/// and the note says how many were compared.
///
/// Scenario: the base's list holds two tests that run and one that is
/// ignored; the change's list holds the three and one more. `listed` is
/// asked on a machine inside a git repository.
///
/// Expected behavior:
/// - it exits clean and prints nothing on standard output;
/// - its one note counts the two tests that the base runs, and not the one
///   it ignores;
/// - git is not asked for the branch's trailers, since no test went.
#[test]
fn two_lists_in_which_every_test_of_the_base_still_runs_are_clean() {
    let fake = machine(BEFORE, AFTER);

    let run = ask(&ASKED, &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        run.err,
        [
            "note: `listed` found each of the 2 test(s) that the runner runs at the base still run in the change."
        ]
    );
    assert!(!fake.ran("git log"));
}

/// A test that went is found unless a trailer of the branch names it, and
/// the trailers, and the file that one names, are read from where the
/// change parts from its base.
///
/// Scenario: the base's list holds two tests that run, and the change's
/// list lacks one of them. `listed` is asked twice: on a branch whose
/// commits carry no trailer, and on one whose commit names the test in a
/// `Test-Change` trailer with a reason, by a file that the base's tree
/// holds; the trailer gives the function's name, which a test that the base
/// ignores ends with too.
///
/// Expected behavior:
/// - with no trailer it exits with findings, and its one finding is
///   exactly the line below: `TEST-016` at the tool's manifest;
/// - with the trailer it exits clean, prints no finding, and its note says
///   that one of the two tests went, named by a trailer: a test that the
///   base does not run is no second test that ends so;
/// - both times git is asked for the trailers of the commits from the
///   merge base, by its first twelve characters, to `HEAD`;
/// - with no trailer the base's tree is asked nothing, and with one it is
///   asked for the trailer's file alone, the options ended before it.
#[test]
fn a_test_that_went_is_found_unless_a_trailer_of_the_branch_names_it() {
    let log =
        "git log --format=%(trailers:key=Known-Finding,key=Test-Change,unfold) 0123456789ab..HEAD";
    let bare = machine(BEFORE, WITHOUT).answering("git log", exits(0, "\n"));
    let named = machine(BEFORE, WITHOUT)
        .answering(
            "git log",
            exits(
                0,
                "Test-Change: tools/xtask/src/ci/plan/tests.rs::a_job_is_due the table gained a job\n",
            ),
        )
        .answering(
            "git ls-tree",
            exits(0, "100644 blob 4f2c\ttools/xtask/src/ci/plan/tests.rs\0"),
        );

    let found = ask(&ASKED, &bare);
    let admitted = ask(&ASKED, &named);

    assert_eq!(found.exit, Exit::Findings);
    assert_eq!(
        found.out,
        [
            "[TEST-016] tools/xtask/Cargo.toml:1: The runner runs the test `ci::plan::tests::a_job_is_due` of `xtask` at the base, and its list of the change does not hold it, and no commit of the branch carries a `Test-Change` trailer that names it. — fix: Keep the test running, or add the trailer `Test-Change: <path>::<test> <reason>` to a commit of the branch: `<path>` is the file under `tools/xtask/` that held the test at the base, and `<test>` an end of `xtask::ci::plan::tests::a_job_is_due`, from a `::` on, that no other test of the crate ends with."
        ]
    );
    assert_eq!((admitted.exit, admitted.out), (Exit::Clean, Vec::new()));
    assert_eq!(
        admitted.err,
        [
            "note: `listed` found 1 of the 2 test(s) that the runner runs at the base not run in the change, each named by a `Test-Change` trailer with its reason."
        ]
    );
    assert_eq!(bare.lines("git log"), [log]);
    assert_eq!(named.lines("git log"), [log]);
    assert_eq!(bare.lines("git ls-tree"), Vec::<String>::new());
    assert_eq!(
        named.lines("git ls-tree"),
        ["git ls-tree -z 0123456789ab -- tools/xtask/src/ci/plan/tests.rs"]
    );
}

/// A trailer's path is a file of the base's tree: a folder, a path that
/// climbs and a path that the base does not hold admit nothing.
///
/// Scenario: the change's list lacks one test that the base runs, and four
/// trailers of the branch name it with a reason, each by another path: a
/// folder of the tool; a path that climbs out of the tool and back; a path
/// from the machine's root; and a file that the base's tree does not hold.
/// Git answers for the base's tree with the folder alone, as a tree.
///
/// Expected behavior:
/// - it exits with one finding, which says that the trailer gives a path
///   that is no file of the base under the tool's folder, and names the
///   first of the four;
/// - git was asked for the two paths that climb nowhere, by name, and for
///   neither of the others.
#[test]
fn a_trailer_s_path_is_a_file_of_the_base_s_tree_or_it_admits_nothing() {
    let trailers = "Test-Change: tools/xtask/src::a_job_is_due it went\n\
        Test-Change: tools/xtask/../xtask/src/ci/plan/tests.rs::a_job_is_due it went\n\
        Test-Change: /tools/xtask/src/ci/plan/tests.rs::a_job_is_due it went\n\
        Test-Change: tools/xtask/src/ci/gone.rs::a_job_is_due it went\n";
    let fake = machine(BEFORE, WITHOUT)
        .answering("git log", exits(0, trailers))
        .answering(
            "git ls-tree",
            exits(0, "040000 tree 9a1b\ttools/xtask/src\0"),
        );

    let run = ask(&ASKED, &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out.len(), 1);
    assert!(run.out[0].contains(
        "and the `Test-Change` trailer that names it gives the path `tools/xtask/src`, which is no file that the base holds under `tools/xtask/`. — fix: "
    ));
    assert_eq!(
        fake.lines("git ls-tree"),
        ["git ls-tree -z 0123456789ab -- tools/xtask/src tools/xtask/src/ci/gone.rs"]
    );
}

/// The two lists are taken under the profile and the configuration that
/// `verify` runs the tests with.
///
/// Scenario: `verify --tests` runs on the clean machine, where every stage
/// runs, and the first command line that its test stage started the runner
/// with is read; then the two scripts of the job `listed` that take the
/// runner's lists, as the table of the workflow holds them.
///
/// Expected behavior:
/// - the stage started the runner under `--profile verify`, with the
///   tool's configuration `xtask:/r/tools/xtask/nextest.toml` and
///   `--user-config-file none`;
/// - each of the two scripts holds the same profile, the same
///   configuration by its path from the checkout that the script stands
///   in, `$PWD`, and the same answer for the user's configuration.
#[test]
fn the_two_lists_are_taken_under_the_profile_and_the_configuration_of_verify() {
    let fake = Fake::clean();

    run("verify --tests", &fake);

    let started = fake.lines("nextest run");
    let first = started.first().map_or("", String::as_str);
    let words: Vec<&str> = first.split(' ').collect();
    let after = |flag: &str| {
        words
            .iter()
            .position(|word| *word == flag)
            .and_then(|at| words.get(at + 1))
            .copied()
            .unwrap_or_default()
    };
    let (profile, config, user) = (
        after("--profile"),
        after("--tool-config-file"),
        after("--user-config-file"),
    );
    assert_eq!(
        (profile, config, user),
        ("verify", "xtask:/r/tools/xtask/nextest.toml", "none")
    );
    let from_the_checkout = config.replacen("xtask:/r/", "xtask:$PWD/", 1);
    for script in [
        LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_AT_THE_BASE,
        LIST_THE_TESTS_THAT_THE_RUNNER_RUNS_IN_THE_CHANGE,
    ] {
        assert!(
            script.contains(&format!(" --profile {profile} ")),
            "{script}"
        );
        assert!(
            script.contains(&format!(" --tool-config-file \"{from_the_checkout}\" ")),
            "{script}"
        );
        assert!(
            script.contains(&format!(" --user-config-file {user} ")),
            "{script}"
        );
    }
}

/// A list that cannot be judged is a failed tool, never a clean answer.
///
/// Scenario: in turn, the file of the base's list is not there; the file of
/// the change's list holds a text that is no list; and the base's list
/// holds one test, which is ignored, so that it runs none.
///
/// Expected behavior:
/// - each exits as a failed tool and prints nothing on standard output;
/// - standard error is exactly the one line beside each: the file, whose
///   list it is, what is wrong with it, and what to write to the files.
#[test]
fn a_list_that_cannot_be_judged_is_a_failed_tool() {
    let fix = "Write what `cargo nextest list --workspace --message-format json` prints at the base and in the change to the two files first, as `.github/workflows/ci.yml` does.";
    let idle = r#"{"rust-suites":{"xtask":{"cwd":"/b/tools/xtask","testcases":{
        "ci::plan::tests::waits":{"filter-match":{"status":"mismatch","reason":"ignored"}}}}}}"#;
    let absent = Fake::clean().with_file("/lists/after.json", AFTER);
    for (fake, said) in [
        (
            absent,
            "The file `/lists/before.json`, the runner's list of the base, cannot be read: No such file or directory.",
        ),
        (
            machine(BEFORE, "{}"),
            "The file `/lists/after.json`, the runner's list of the change, is no list of tests. It holds no object `rust-suites`.",
        ),
        (
            machine(idle, AFTER),
            "The file `/lists/before.json`, the runner's list of the base, holds no test that runs, and a list that holds none cannot show that none went.",
        ),
    ] {
        let run = ask(&ASKED, &fake);

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{said}"
        );
        assert_eq!(
            run.err,
            [format!("tool `xtask` failed: {said} — fix: {fix}")],
            "{said}"
        );
    }
}

/// A command line of `listed` that cannot be read is refused.
///
/// Scenario: `listed` with no argument; with each of its four arguments
/// left out in turn; with `--before` twice; with `--base` given no value;
/// and with an argument that `plan` takes.
///
/// Expected behavior:
/// - each ends as a failed tool, with nothing on standard output;
/// - the one with no `--after` says so, with the usage of the workflow's
///   commands as its fix, exactly as the line below.
#[test]
fn a_command_line_of_listed_that_cannot_be_read_is_refused() {
    let without = |left_out: &str| -> Vec<&str> {
        let at = ASKED
            .iter()
            .position(|word| *word == left_out)
            .expect("the argument is one of the four");
        ASKED
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != at && *index != at + 1)
            .map(|(_, word)| *word)
            .collect()
    };
    let mut twice = ASKED.to_vec();
    twice.extend(["--before", "/lists/other.json"]);
    for args in [
        vec!["listed"],
        without("--base"),
        without("--base-tree"),
        without("--before"),
        without("--after"),
        twice,
        vec!["listed", "--base"],
        vec!["listed", "--stage", "pr"],
    ] {
        let run = ask(&args, &machine(BEFORE, AFTER));

        assert_eq!(
            (run.exit, run.out),
            (Exit::ToolFailed, Vec::new()),
            "{args:?}"
        );
    }
    let run = ask(&without("--after"), &machine(BEFORE, AFTER));

    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `listed` needs `--after`. — fix: Run `cargo xtask plan --stage pr --base REF [--head REF] [--main PLAN] [--summary FILE]`, `cargo xtask plan --stage main`, `cargo xtask listed --base REF --base-tree DIR --before FILE --after FILE`, `cargo xtask verdict --due JOBS --jobs FILE`, `cargo xtask drift --expected FILE --answer FILE [--summary FILE]` or `cargo xtask scanned --stream FILE [--report FILE] [--plain FILE] [--summary FILE]`."
        ]
    );
}
