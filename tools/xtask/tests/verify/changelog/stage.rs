// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the stage `changelog` stands to the list, to git and to the base of
//! a change, on the fake machine alone: its place among the stages, a
//! machine outside git, `verify --all`, a base that names no commit, and a
//! git that fails while the base is read.

use xtask::finding::Exit;

use super::case::{asked_of_the_base, measured_from, ran};
use crate::changes::stage_names;
use crate::fake::{Answer, Fake, NOT_A_REPOSITORY, exits, heads, run, tool_lines};
use crate::upstream::recorded;

/// The case of seven faulty files, where no file of a surface is touched.
const FORM: &str = include_str!("../cases/changelog/form.txt");

/// The case of a surface's file altered and another's removed, with no file
/// that answers.
const ALTERED: &str = include_str!("../cases/changelog/altered.txt");

/// The case of a file with a surface's ending that no row names.
const UNNAMED: &str = include_str!("../cases/changelog/unnamed.txt");

/// The case of a schema altered while the waiting file is only respaced and
/// copied.
const SAME_WORDS: &str = include_str!("../cases/changelog/same-words.txt");

/// The case of a row whose path is rewritten to name nothing.
const NARROWED: &str = include_str!("../cases/changelog/narrowed.txt");

/// The case of a change that owes nothing more.
const CONTROL: &str = include_str!("../cases/changelog/control.txt");

/// The stage `changelog` is in the list once, after the sizes and before
/// the tests.
///
/// Scenario: the names of the stages of `verify` are read from the list, in
/// its order.
///
/// Expected behavior:
/// - `sizes`, `changelog` and `nextest` are each in the list once;
/// - `changelog` comes after `sizes`, and before `nextest`, the first of the
///   stages that run tests.
#[test]
fn the_stage_changelog_is_in_the_list_once_after_the_sizes_and_before_the_tests() {
    let stages = stage_names().expect("the clean machine answers cargo");

    let at = |name: &str| -> Vec<usize> {
        stages
            .iter()
            .enumerate()
            .filter(|(_, stage)| *stage == name)
            .map(|(index, _)| index)
            .collect()
    };
    let (sizes, changelog, nextest) = (at("sizes"), at("changelog"), at("nextest"));
    assert_eq!((sizes.len(), changelog.len(), nextest.len()), (1, 1, 1));
    assert!(
        sizes[0] < changelog[0] && changelog[0] < nextest[0],
        "{stages:?}"
    );
}

/// Outside a git repository the files and the table are still held, no
/// change is held to what it owes, and the stage's note says so.
///
/// Scenario: four recorded cases are each run on a machine that is outside
/// git, where no base is known: seven faulty files under `changes/`; a file
/// with a surface's ending that no row names; a row whose path names nothing,
/// at line 25 of the table; and a surface's file altered with no file that
/// answers.
///
/// Expected behavior:
/// - the first prints the seven findings that its real run printed, which
///   need no base, and exits with findings;
/// - the second prints the one finding that its real run printed, which
///   needs none either;
/// - the third prints two `[surfaces]` findings, at the schema that no row
///   names and at the path's line in the table;
/// - the fourth prints nothing and exits clean: what a change owes is known
///   only against a base, and the note of the stage says that no base is
///   known.
#[test]
fn outside_git_the_files_and_the_table_are_still_held_and_no_change_to_what_it_owes() {
    let outside = |case: &str| {
        let fake = recorded(case).fake.answering(
            "git rev-parse --show-toplevel",
            Answer::Exits(128, String::new(), NOT_A_REPOSITORY.to_owned()),
        );
        run("verify --fast", &fake)
    };

    let form = outside(FORM);

    assert_eq!(form.out, recorded(FORM).printed);
    assert_eq!(form.exit, Exit::Findings);

    let unnamed = outside(UNNAMED);

    assert_eq!(unnamed.out, recorded(UNNAMED).printed);

    let narrowed = outside(NARROWED);

    assert_eq!(
        heads(&narrowed.out),
        [
            "[surfaces] crates/formats/schemas/output.v1.json:1",
            "[surfaces] tools/xtask/surfaces.toml:25",
        ]
    );

    let altered = outside(ALTERED);

    assert_eq!((altered.exit, &altered.out), (Exit::Clean, &Vec::new()));
    assert!(
        altered.err.contains(
            &"note: `changelog` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). No base is known, so each file of `changes/` was held to its form and the table to the tree, and no change was held to what it owes."
                .to_owned()
        ),
        "{:?}",
        altered.err
    );
}

/// Under `--all` a change is still held to what it owes.
///
/// Scenario: the recorded case of a surface's file altered and another's
/// removed is run as `verify --all --fast --base main`: every stage runs
/// over the whole workspace, and the changed set is unknown to those that
/// choose by it.
///
/// Expected behavior:
/// - the run exits with findings, and prints the two that the recorded run
///   printed;
/// - the note of the stage counts both and adds nothing: a base is known.
#[test]
fn under_all_a_change_is_still_held_to_what_it_owes() {
    let recorded = recorded(ALTERED);

    let run = run("verify --all --fast --base main", &recorded.fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, recorded.printed);
    assert!(ran(&run, 2), "{:?}", run.err);
}

/// A base that names no commit held nothing, so that nothing is owed
/// against it.
///
/// Scenario: the recorded case of a schema altered while the file that
/// waits for its surface is only respaced and copied, on a machine whose
/// git says that the commit which the change is measured from names none,
/// as in a repository without a commit.
///
/// Expected behavior:
/// - the run prints nothing and exits clean: no file was stated before, and
///   no file of `changes/` said anything before;
/// - the stage ran, and found nothing.
#[test]
fn a_base_that_names_no_commit_held_nothing_so_that_nothing_is_owed_against_it() {
    let asked = format!(
        "git rev-parse --verify --quiet {}^{{commit}}",
        measured_from(SAME_WORDS)
    );
    let fake = recorded(SAME_WORDS).fake.answering(&asked, exits(1, ""));

    let run = run("verify --fast --base main", &fake);

    assert_eq!((run.exit, &run.out), (Exit::Clean, &Vec::new()));
    assert!(ran(&run, 0), "{:?}", run.err);
}

/// A git that fails while the base is read is a failed tool, and no finding
/// of a change is given without its base.
///
/// Scenario: the recorded case of a surface's file altered and another's
/// removed, on a machine whose git fails when it is asked which of the
/// change's paths the base holds.
///
/// Expected behavior:
/// - the run exits as a failed tool, and prints no finding;
/// - one line names `git ls-tree`, says that it failed while the base of
///   the change was read, with what git printed, and gives the fix.
#[test]
fn a_git_that_fails_while_the_base_is_read_is_a_failed_tool() {
    let fake = recorded(ALTERED).fake.answering(
        asked_of_the_base(ALTERED),
        Answer::Exits(128, String::new(), "fatal: not a tree object\n".to_owned()),
    );

    let run = run("verify --fast --base main", &fake);

    assert_eq!((run.exit, heads(&run.out)), (Exit::ToolFailed, Vec::new()));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `git ls-tree` failed while the base of the change was read. It printed: fatal: not a tree object. — fix: Run `git ls-tree` in the repository to read its error, and correct what stops it."
        ]
    );
}

/// A change that touches nothing of the changelog asks nothing of git.
///
/// Scenario: on the clean machine, in git, the change against `main` alters
/// the README alone: no file of `changes/`, no file of a surface and not
/// the table.
///
/// Expected behavior:
/// - the run exits clean;
/// - the stage did not ask git which paths the base holds, nor what its
///   index holds of the surfaces' files.
#[test]
fn a_change_that_touches_nothing_of_the_changelog_asks_nothing_of_git() {
    let fake = Fake::clean().in_git("M\0README.md\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert!(!fake.ran("git ls-tree -r -z --name-only"));
    assert!(!fake.ran("git ls-files -z -s"));
}

/// The base is asked what a waiting file said, and never about a file that
/// the change adds.
///
/// Scenario: the recorded control, whose change rewrites the text of a file
/// that waits under `changes/` and adds another.
///
/// Expected behavior:
/// - the stage asked git for the base's text of the file that waited;
/// - it did not ask for the base's text of the file that the change adds,
///   which the base does not hold.
#[test]
fn the_base_is_asked_what_a_waiting_file_said_and_never_about_a_file_that_the_change_adds() {
    let recorded = recorded(CONTROL);
    let from = measured_from(CONTROL);

    let _ = run("verify --fast --base main", &recorded.fake);

    assert!(
        recorded
            .fake
            .ran(&format!("git show {from}:./changes/output-line.toml"))
    );
    assert!(
        !recorded
            .fake
            .ran(&format!("git show {from}:./changes/success-reworded.toml"))
    );
}
