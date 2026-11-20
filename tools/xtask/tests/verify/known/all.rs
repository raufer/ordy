// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `known` under `verify --all`, where the changed set is unknown
//! to the stages and the change against the base is kept beside it: the
//! stage still judges that change, and a full run always judges the list's
//! form.

use super::stand_in::Asked;
use super::{recorded, stand_in_run};
use crate::fake::{Fake, heads, run};

/// The first note of a run that `--all` asked for, on the fake machine's
/// one commit and the count of paths given.
fn asked_for_all(paths: usize) -> String {
    format!(
        "note: `--all` asks for every stage over the whole workspace; the change against `main`, from `0123456789ab`, holds {paths} path(s), which the stages that judge a change against its base read. Every stage runs."
    )
}

/// Under `--all` a removed test is still `TEST-016`.
///
/// Scenario: the recorded branch that deletes one test, judged by `verify
/// --fast --all --base main`, so that the changed set is unknown to the
/// stages and the change against the base is kept beside it.
///
/// Expected behavior:
/// - the run says that `--all` asked for every stage;
/// - the one `TEST-016` finding of the same branch without `--all`.
#[test]
fn under_all_a_removed_test_is_still_test_016() {
    let recorded = recorded(include_str!("../cases/known/test-removed.txt"));

    let run = run("verify --fast --all --base main", &recorded.fake);

    assert!(
        run.err
            .first()
            .is_some_and(|note| note.starts_with("note: `--all` asks for every stage"))
    );
    assert_eq!(heads(&run.out), ["[TEST-016] tools/xtask/src/finding.rs:1"]);
}

/// Under `--all` a row added to the list is still `KNOWN-001`.
///
/// Scenario: the recorded branch that adds two rows with no trailer, judged
/// by the stand-in's stages as `verify --fast --all` runs its own.
///
/// Expected behavior:
/// - one `KNOWN-001` finding at each row, as without `--all`;
/// - the stand-in's note does not say that the list made it run over the
///   whole workspace: it ran so already.
#[test]
fn under_all_a_row_added_to_the_list_is_still_known_001() {
    let recorded = recorded(include_str!("../cases/known/known-new.txt"));

    let run = stand_in_run(&recorded.fake, Asked::All);

    assert_eq!(
        heads(&run.out),
        ["[KNOWN-001] known.toml:10", "[KNOWN-001] known.toml:13"]
    );
    assert!(run.err.contains(
        &"note: `stand-in` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).".to_owned()
    ));
}

/// A run over the whole workspace judges the list's form, whatever changed.
///
/// Scenario: `README.md` is the one changed path, the list holds a table
/// that it may never hold, and `verify --fast --all --base main` runs.
///
/// Expected behavior:
/// - the run says that `--all` asked for every stage, with the change's one
///   path;
/// - `known` runs, and its one finding is the table's.
#[test]
fn a_run_over_the_whole_workspace_judges_the_list_s_form_whatever_changed() {
    let fake = Fake::clean()
        .in_git("M\0README.md\0", "")
        .with_file("/r/known.toml", "[TEST-016]\n\"a.rs: x\" = \"kept\"\n");

    let run = run("verify --fast --all --base main", &fake);

    assert_eq!(run.err.first(), Some(&asked_for_all(1)));
    assert_eq!(heads(&run.out), ["[known] known.toml:1"]);
    assert!(
        run.err
            .iter()
            .all(|note| !note.contains("`known` did not run"))
    );
}
