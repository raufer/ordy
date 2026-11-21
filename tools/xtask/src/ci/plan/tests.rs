// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{BUILT, Due, JOBS, Job, MERGED, On, against, answer, answered, due, unasked, union};
use crate::affected::WORKSPACE_FILES;
use crate::changed::{Base, Change, Changed};

/// The root manifest, as committed, which names the workspace's members.
const ROOT_MANIFEST: &str = include_str!("../../../../../Cargo.toml");

/// A stand-in table: the job that plans; one that a pull request is due
/// only when the change holds a path under `crates/` or the root manifest;
/// one that `main` alone is due, for a path under `python/`; and one that a
/// pull request alone is due.
const STAND_INS: [Job; 4] = [
    Job {
        name: "plan",
        pull_request: Due::Always,
        main: Due::Always,
    },
    Job {
        name: "listed",
        pull_request: Due::Touching(&["crates/", "Cargo.toml"]),
        main: Due::Never,
    },
    Job {
        name: "wheels",
        pull_request: Due::Never,
        main: Due::Touching(&["python/"]),
    },
    Job {
        name: "smoke",
        pull_request: Due::Always,
        main: Due::Never,
    },
];

fn change(paths: &[&str]) -> Change {
    Change::Known {
        base: "main".to_owned(),
        from: "0123456789ab".to_owned(),
        paths: paths
            .iter()
            .map(|path| Changed {
                path: (*path).to_owned(),
                deleted: false,
            })
            .collect(),
    }
}

/// The repository's own table owes `plan`, `verify` and `scan` on every
/// run, and `listed` on no run that changes a document alone.
///
/// Scenario: the committed table is asked about a change to a document,
/// on a pull request and on `main`.
///
/// Expected behavior:
/// - each is due `plan`, `verify` and `scan`, in that order, and no other
///   job.
#[test]
fn the_repository_s_table_owes_plan_verify_and_scan_on_every_run() {
    for on in [On::PullRequest, On::Main] {
        assert_eq!(
            due(on, &change(&["README.md"]), &JOBS),
            ["plan", "verify", "scan"],
            "{on:?}"
        );
    }
}

/// The repository's own table owes `listed` on a pull request whose change
/// holds a path that a test is built from, and never on `main`.
///
/// Scenario: the committed table is asked about a change that holds a
/// document and one more path, in turn: a file of a crate, a file of the
/// tool, and each of the eleven files outside them that every crate's
/// build or tests read, by the names written below; then a document whose
/// path holds `crates/` inside it.
///
/// Expected behavior:
/// - on a pull request each of the thirteen is due `plan`, `verify`,
///   `listed` and `scan`, in that order;
/// - on `main` each is due `plan`, `verify` and `scan` alone;
/// - the document that only holds a watched path inside its own is due
///   `plan`, `verify` and `scan` alone on a pull request.
#[test]
fn the_repository_s_table_owes_listed_on_a_pull_request_that_holds_what_a_test_is_built_from() {
    for path in [
        "crates/formats/src/lib.rs",
        "tools/xtask/tests/verify/main.rs",
        "Cargo.toml",
        "Cargo.lock",
        ".cargo/config.toml",
        ".cargo/config",
        "rust-toolchain.toml",
        "rust-toolchain",
        "clippy.toml",
        ".clippy.toml",
        "rustfmt.toml",
        ".rustfmt.toml",
        ".config/nextest.toml",
    ] {
        let changed = change(&["README.md", path]);

        assert_eq!(
            due(On::PullRequest, &changed, &JOBS),
            ["plan", "verify", "listed", "scan"],
            "{path}"
        );
        assert_eq!(
            due(On::Main, &changed, &JOBS),
            ["plan", "verify", "scan"],
            "{path}"
        );
    }
    assert_eq!(
        due(On::PullRequest, &change(&["docs/crates/x.md"]), &JOBS),
        ["plan", "verify", "scan"]
    );
}

/// Every member of the workspace, and every file that every crate's build
/// or tests read, lies under a path that `listed` watches.
///
/// Scenario: the members are those that the committed root manifest names
/// under `members`, read from the file itself, and the entries of
/// `WORKSPACE_FILES`, the tool's list of the files outside every crate that
/// every crate's build or tests read; each is looked up among the paths
/// that make `listed` due.
///
/// Expected behavior:
/// - the root manifest names the tool, `tools/xtask`, among its members;
/// - a file in each member's folder opens with a watched path;
/// - each entry of `WORKSPACE_FILES` opens with a watched path.
#[test]
fn every_member_and_every_file_that_every_build_reads_is_under_a_path_that_listed_watches() {
    let (_, after) = ROOT_MANIFEST
        .split_once("members = [")
        .expect("the root manifest names its members");
    let (list, _) = after.split_once(']').expect("the list of members ends");
    let members: Vec<&str> = list.split('"').skip(1).step_by(2).collect();
    assert!(members.contains(&"tools/xtask"), "{members:?}");

    for member in members {
        let file = format!("{member}/Cargo.toml");
        assert!(
            BUILT.iter().any(|watched| file.starts_with(watched)),
            "{member}"
        );
    }
    for file in WORKSPACE_FILES {
        assert!(
            BUILT.iter().any(|watched| file.starts_with(watched)),
            "{file}"
        );
    }
}

/// A job is due as its row says for what the run is on.
///
/// Scenario: the stand-in table is asked about a change to a document
/// that no job watches, on a pull request and on `main`; then about a
/// change under `crates/`, and one to the root manifest, on a pull
/// request; then about a change under `python/` on `main`; then about a
/// document whose path holds `crates/` inside it.
///
/// Expected behavior:
/// - a pull request is due the jobs that are always due on it, and not
///   the one that watches other paths, nor the one that is never due;
/// - `main` is due the job that is always due on it, and not the one
///   that watches other paths;
/// - a watched path makes its job due, at each of the two that the pull
///   request's job watches, and at the one that the job of `main` watches;
/// - a path that only holds a watched one inside it does not.
#[test]
fn a_job_is_due_as_its_row_says_for_what_the_run_is_on() {
    let document = change(&["README.md"]);

    assert_eq!(
        due(On::PullRequest, &document, &STAND_INS),
        ["plan", "smoke"]
    );
    assert_eq!(due(On::Main, &document, &STAND_INS), ["plan"]);
    for watched in ["crates/formats/src/lib.rs", "Cargo.toml"] {
        assert_eq!(
            due(
                On::PullRequest,
                &change(&["README.md", watched]),
                &STAND_INS
            ),
            ["plan", "listed", "smoke"],
            "{watched}"
        );
    }
    assert_eq!(
        due(On::Main, &change(&["python/tests/test_x.py"]), &STAND_INS),
        ["plan", "wheels"]
    );
    assert_eq!(
        due(On::PullRequest, &change(&["docs/crates/x.md"]), &STAND_INS),
        ["plan", "smoke"]
    );
}

/// The plan fails closed: a change that it cannot rule out owes every
/// job that the run can owe.
///
/// Scenario: on a pull request, the changed set is unread; then empty;
/// then it holds, in turn, one path under each of the four that decide
/// the plan, beside a document.
///
/// Expected behavior:
/// - each owes the job that watches other paths as well;
/// - none owes the job that a pull request is never due.
#[test]
fn a_change_that_the_plan_cannot_rule_out_owes_every_job_the_run_can_owe() {
    let everything = ["plan", "listed", "smoke"];

    assert_eq!(
        due(
            On::PullRequest,
            &Change::Unknown("No git.".to_owned()),
            &STAND_INS
        ),
        everything
    );
    assert_eq!(due(On::PullRequest, &change(&[]), &STAND_INS), everything);
    for path in [
        ".github/workflows/ci.yml",
        "tools/xtask/src/ci/plan.rs",
        "Cargo.lock",
        "rust-toolchain.toml",
    ] {
        assert_eq!(
            due(On::PullRequest, &change(&["README.md", path]), &STAND_INS),
            everything,
            "{path}"
        );
    }
}

/// A pull request's plan is what its planner names and what the planner
/// of the base names: wider, and never narrower.
///
/// Scenario: this planner names `plan` and `smoke`. The planner of the
/// base printed, in turn: the same two; `plan` alone; `plan`, `listed`
/// and two jobs that this table does not hold, one of them twice, with a
/// line before its answer; and two answers, of which the second names one
/// job more.
///
/// Expected behavior:
/// - the same two give the two;
/// - a base that names fewer narrows nothing;
/// - a base that names more adds each once, after this planner's, by
///   name;
/// - of two answers the first is read, and the second adds nothing.
#[test]
fn a_pull_request_s_plan_is_what_either_planner_names() {
    let heads = ["plan", "smoke"];

    assert_eq!(
        union(&heads, "due=plan smoke\n", &STAND_INS),
        ["plan", "smoke"]
    );
    assert_eq!(union(&heads, "due=plan\n", &STAND_INS), ["plan", "smoke"]);
    assert_eq!(
        union(
            &heads,
            "against=abc\ndue=plan zeta listed alpha zeta\n",
            &STAND_INS
        ),
        ["plan", "smoke", "alpha", "listed", "zeta"]
    );
    assert_eq!(
        union(&heads, "due=plan\ndue=plan listed\n", &STAND_INS),
        ["plan", "smoke"]
    );
}

/// A planner of the base that did not answer owes every job that the table
/// names, whatever its row says.
///
/// Scenario: this planner names `plan` and `smoke`, and the planner of
/// the base printed, in turn: nothing; a line that is no plan; a plan
/// that names no job; and a plan of spaces.
///
/// Expected behavior:
/// - each gives every job of the table, in the table's order: the one that
///   watches other paths, and the one that a pull request is never due,
///   among them.
#[test]
fn a_planner_of_the_base_that_did_not_answer_owes_every_job_the_table_names() {
    for mains in ["", "error: no such command\n", "due=\n", "due=   \n"] {
        assert_eq!(
            union(&["plan", "smoke"], mains, &STAND_INS),
            ["plan", "listed", "wheels", "smoke"],
            "{mains:?}"
        );
    }
}

/// The plan of a run, with what the planner of the base did to it.
///
/// Scenario: over the stand-in table, for a change to a document: a run
/// on `main`, with an answer of the base given all the same; a pull
/// request with no answer of the base asked for; with the same answer;
/// with no answer; and with an answer that names two jobs more.
///
/// Expected behavior:
/// - `main` is due every job it can owe, the one that watches paths the
///   change does not hold among them: on `main` the change is not read,
///   and neither is the answer given;
/// - a pull request alone is due what this planner names, with no note;
/// - the same answer adds nothing, and no note;
/// - no answer owes every job that the table names, and the note says that
///   the base could not be asked, what the run owes for it, and that the
///   base said nothing;
/// - a wider answer adds its jobs, and the note names them.
#[test]
fn the_plan_of_a_run_says_what_the_planner_of_the_base_did_to_it() {
    let document = change(&["README.md"]);
    let plan = |on, mains| answer(on, &document, mains, &STAND_INS);
    let none = Vec::<String>::new();

    assert_eq!(
        plan(On::Main, Some("due=plan listed smoke\n")),
        (vec!["plan".to_owned(), "wheels".to_owned()], none.clone())
    );
    let heads = vec!["plan".to_owned(), "smoke".to_owned()];
    assert_eq!(plan(On::PullRequest, None), (heads.clone(), none.clone()));
    assert_eq!(
        plan(On::PullRequest, Some("due=smoke plan\n")),
        (heads, none)
    );
    assert_eq!(
        plan(On::PullRequest, Some("")),
        (
            vec![
                "plan".to_owned(),
                "listed".to_owned(),
                "wheels".to_owned(),
                "smoke".to_owned()
            ],
            vec!["the planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds. The base said nothing in place of a plan.".to_owned()]
        )
    );
    assert_eq!(
        plan(On::PullRequest, Some("due=plan listed zeta\n")),
        (
            vec![
                "plan".to_owned(),
                "smoke".to_owned(),
                "listed".to_owned(),
                "zeta".to_owned()
            ],
            vec!["the planner of the base adds `listed` and `zeta` to the plan.".to_owned()]
        )
    );
}

/// A pull request is judged against its base, and `main` against itself.
///
/// Scenario: a base is given on a pull request, then none; a base is
/// given on `main`, then none.
///
/// Expected behavior:
/// - the pull request's change is judged against the base as given;
/// - a pull request with no base is refused, in a sentence that names
///   `--base`;
/// - `main` is judged against `HEAD`, whatever base is given.
#[test]
fn a_pull_request_is_judged_against_its_base_and_main_against_itself() {
    let sha = "0123456789abcdef0123456789abcdef01234567";

    assert_eq!(
        against(On::PullRequest, &Base::Given(sha.to_owned())),
        Ok(sha.to_owned())
    );
    assert_eq!(
        against(On::PullRequest, &Base::Default),
        Err("`plan --stage pr` is given no `--base`, so the change cannot be judged against the commit it merges into.".to_owned())
    );
    assert_eq!(
        against(On::Main, &Base::Given(sha.to_owned())),
        Ok("HEAD".to_owned())
    );
    assert_eq!(against(On::Main, &Base::Default), Ok(MERGED.to_owned()));
}

/// `--stage` names a pull request or `main`, and nothing else.
///
/// Scenario: the words `pr`, `main`, `queue`, `PR` and the empty word.
///
/// Expected behavior:
/// - the first two name what a run is on, and the rest name nothing.
#[test]
fn stage_names_a_pull_request_or_main_and_nothing_else() {
    assert_eq!(On::named("pr"), Some(On::PullRequest));
    assert_eq!(On::named("main"), Some(On::Main));
    for word in ["queue", "PR", ""] {
        assert_eq!(On::named(word), None, "{word:?}");
    }
}

/// An answer of the base is a line that opens with `due=`, and no other.
///
/// Scenario: what was kept of the base's answer is, in turn: a plan on its
/// own line; the same plan after a space, and after a tab; the same plan
/// after other words on its line; and a plan under a line that the base
/// printed first.
///
/// Expected behavior:
/// - the plan on its own line names its two jobs;
/// - an indented line names none, and neither does a plan that other words
///   stand before: the base gave no plan;
/// - a plan on a later line of its own is read.
#[test]
fn an_answer_of_the_base_is_a_line_that_opens_with_due_and_no_other() {
    assert_eq!(answered("due=plan verify\n"), ["plan", "verify"]);
    for indented in [
        " due=plan verify\n",
        "\tdue=plan verify\n",
        "the plan: due=plan verify\n",
    ] {
        assert_eq!(answered(indented), Vec::<&str>::new(), "{indented:?}");
    }
    assert_eq!(
        answered("warning: unused\ndue=plan verify\n"),
        ["plan", "verify"]
    );
}

/// A base that gave no plan is said so, with the first line that it said in
/// its place, and a base that gave one is not.
///
/// Scenario: what was kept of the base's answer is, in turn: nothing; lines
/// of spaces alone; a refusal of two lines under a blank line; one line of
/// 300 letters; and a plan under a warning.
///
/// Expected behavior:
/// - nothing, and spaces alone, are the sentence below that ends "The base
///   said nothing in place of a plan.";
/// - the refusal is the same sentence with its first line that holds words,
///   and not its second;
/// - the long line is cut to its first 200 characters;
/// - the plan is no such sentence at all.
#[test]
fn a_base_that_gave_no_plan_is_said_so_with_the_first_line_that_it_said() {
    let opening = "the planner of the base could not be asked, so this run owes every job that the plan's table names, whatever the change holds.";

    for nothing in ["", "  \n\t\n"] {
        assert_eq!(
            unasked(nothing),
            Some(format!(
                "{opening} The base said nothing in place of a plan."
            )),
            "{nothing:?}"
        );
    }
    assert_eq!(
        unasked("\n  tool `xtask` failed: `plan` takes no argument `--head`.  \nsecond line\n"),
        Some(format!(
            "{opening} In place of a plan the base said: tool `xtask` failed: `plan` takes no argument `--head`."
        ))
    );
    assert_eq!(
        unasked(&"x".repeat(300)),
        Some(format!(
            "{opening} In place of a plan the base said: {}",
            "x".repeat(200)
        ))
    );
    assert_eq!(unasked("warning: unused\ndue=plan verify\n"), None);
}
