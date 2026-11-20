// SPDX-License-Identifier: MIT OR Apache-2.0
//! What no recorded run of the stage `changelog` reaches, on the fake
//! machine alone: where the stage stands in the list, a machine outside git,
//! `verify --all`, a table of surfaces that is missing or has a fault, an
//! entry of `changes/` that is no file, and a file that waited there and
//! that the change alters.

use std::path::Path;

use xtask::finding::Exit;

use crate::changes::stage_names;
use crate::fake::{Answer, NOT_A_REPOSITORY, SURFACES, exits, heads, run};
use crate::upstream::recorded;

/// The case of six files with one fault each, where no pin moves.
const FORM: &str = include_str!("../cases/changelog/form.txt");

/// The case of two pins moved with no file that names their surface.
const PINS: &str = include_str!("../cases/changelog/pins.txt");

/// The case of a change that the lints admit.
const CONTROL: &str = include_str!("../cases/changelog/control.txt");

/// The stage `changelog` is a lint that runs after the sizes and before the
/// tests.
///
/// Scenario: the names of the stages of `verify` are read from the list, in
/// its order.
///
/// Expected behavior:
/// - `changelog` is in the list once;
/// - it comes after `sizes`, and before `nextest`, the first of the stages
///   that run tests.
#[test]
fn the_stage_changelog_runs_after_the_sizes_and_before_the_tests() {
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

/// Outside a git repository each file is still held to its form, no change
/// is held to bring one, and the stage's note says so.
///
/// Scenario: the recorded case of six faulty files, and the recorded case
/// of two pins moved, each on a machine that is outside git, where no base
/// is known.
///
/// Expected behavior:
/// - the first still prints its six findings, which need no base;
/// - the second is clean: a pin is known to have moved only against a
///   base, and the note of the stage says that no base is known.
#[test]
fn outside_git_each_file_is_held_to_its_form_and_no_change_to_bring_one() {
    let outside = |case: &str| {
        let fake = recorded(case).fake.answering(
            "git rev-parse --show-toplevel",
            Answer::Exits(128, String::new(), NOT_A_REPOSITORY.to_owned()),
        );
        run("verify --fast", &fake)
    };

    let form = outside(FORM);

    assert_eq!(form.exit, Exit::Findings);
    assert_eq!(form.out, recorded(FORM).printed);

    let pins = outside(PINS);

    assert_eq!((pins.exit, &pins.out), (Exit::Clean, &Vec::new()));
    assert!(
        pins.err.contains(
            &"note: `changelog` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). No base is known, so each file of `changes/` was held to its form, and no change was held to bring one."
                .to_owned()
        ),
        "{:?}",
        pins.err
    );
}

/// Under `--all` a change is still held to bring its file.
///
/// Scenario: the recorded case of two pins moved, run as `verify --all
/// --fast --base main`: every stage runs over the whole workspace, and the
/// changed set is unknown to those that choose by it.
///
/// Expected behavior:
/// - the run prints the two findings that the recorded run printed;
/// - the note of the stage adds nothing: a base is known.
#[test]
fn under_all_a_change_is_still_held_to_bring_its_file() {
    let recorded = recorded(PINS);

    let run = run("verify --all --fast --base main", &recorded.fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, recorded.printed);
    assert!(
        run.err.contains(
            &"note: `changelog` ran in 0.00 s, with 2 finding(s) and 0 failed tool(s).".to_owned()
        ),
        "{:?}",
        run.err
    );
}

/// A table of surfaces that is missing is one finding, and nothing is
/// judged by it.
///
/// Scenario: the recorded case of six faulty files, on a machine whose tree
/// holds no table of surfaces.
///
/// Expected behavior:
/// - one `[surfaces]` finding at the table's first line, which says to
///   restore it;
/// - none of the six findings of the files.
#[test]
fn a_table_of_surfaces_that_is_missing_is_one_finding_and_nothing_is_judged_by_it() {
    let mut fake = recorded(FORM).fake;
    fake.files.retain(|(path, _)| path != Path::new(SURFACES.0));

    let run = run("verify --fast --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[surfaces] tools/xtask/surfaces.toml:1: The table of surfaces, `tools/xtask/surfaces.toml`, is missing or is not UTF-8 text. — fix: Restore `tools/xtask/surfaces.toml`, which holds one row for each surface that `docs/versioning.md` lists."
        ]
    );
}

/// A table of surfaces with a fault is its findings alone, and nothing is
/// judged by it.
///
/// Scenario: the recorded case of two pins moved, on a machine whose table
/// holds one row with a tier that is no tier, at line 3.
///
/// Expected behavior:
/// - one `[surfaces]` finding at line 3 of the table;
/// - neither of the two findings of the pins.
#[test]
fn a_table_of_surfaces_with_a_fault_is_its_findings_alone() {
    let fake = recorded(PINS).fake.with_file(
        SURFACES.0,
        "[[surface]]\nname = \"output.v1\"\ntier = \"internal\"\npins = [\"crates/formats/schemas/output.v1.json\"]\n",
    );

    let run = run("verify --fast --base main", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[surfaces] tools/xtask/surfaces.toml:3"]);
}

/// An entry of `changes/` whose name opens with a dot is no change's file,
/// and one that is no file of text is a finding.
///
/// Scenario: the recorded control, on a machine whose `changes/` also holds
/// `.gitkeep`, an empty file, and then a folder, `old`, with a file in it.
///
/// Expected behavior:
/// - with `.gitkeep`, the run is clean: the entry is not held to the form;
/// - with the folder, one `CHANGE-001` finding at `changes/old`, which says
///   that the entry is no file of text.
#[test]
fn an_entry_that_opens_with_a_dot_is_no_change_s_file_and_one_that_is_no_file_is_a_finding() {
    let hidden = recorded(CONTROL).fake.with_file("/r/changes/.gitkeep", "");

    let run_hidden = run("verify --fast --base main", &hidden);

    assert_eq!(
        (run_hidden.exit, &run_hidden.out),
        (Exit::Clean, &Vec::new())
    );

    let folder = recorded(CONTROL)
        .fake
        .with_file("/r/changes/old/describe-command.toml", "");

    let run_folder = run("verify --fast --base main", &folder);

    assert_eq!(
        run_folder.out,
        [
            "[CHANGE-001] changes/old:1: This entry of `changes/` is not a file of UTF-8 text, so it is no change's file. — fix: Write it as a TOML file in UTF-8, or remove it; every entry directly under `changes/` is a change's file."
        ]
    );
}

/// A file that waited under `changes/` and that the change alters is
/// brought.
///
/// Scenario: the recorded case of two pins moved, where
/// `changes/output-line.toml` names `output.v1` and waits untouched; then
/// the same change, which now also alters that file.
///
/// Expected behavior:
/// - untouched, the file answers for nothing: the finding at the schema is
///   printed;
/// - altered, it is brought: the finding at the schema goes, and the one at
///   the golden, whose surface no file that the change brings names, stays.
#[test]
fn a_file_that_waited_under_changes_and_that_the_change_alters_is_brought() {
    let untouched = recorded(PINS);

    let before = run("verify --fast --base main", &untouched.fake);

    assert_eq!(
        heads(&before.out),
        [
            "[CHANGE-002] crates/faces/cli/tests/it/goldens/json/tree.json:1",
            "[CHANGE-002] crates/formats/schemas/output.v1.json:1",
        ]
    );

    let altered = recorded(PINS).fake.answering(
        "git diff --name-status",
        exits(
            0,
            "M\0changes/output-line.toml\0M\0crates/faces/cli/tests/it/goldens/json/tree.json\0M\0crates/formats/schemas/output.v1.json\0",
        ),
    );

    let after = run("verify --fast --base main", &altered);

    assert_eq!(
        heads(&after.out),
        ["[CHANGE-002] crates/faces/cli/tests/it/goldens/json/tree.json:1"]
    );
}
