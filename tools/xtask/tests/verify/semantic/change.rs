// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change is asked, and what each answer becomes: a finding, an
//! inherited one, a dismissed one, or a finding of the command's own.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, heads};
use crate::semantic::far::{FINDING, Far, HEAD, PATH, RULE, RULES, notes, planted, ran, report};

mod dismissals;
mod edited;
mod floor;
mod inherited;
mod thrice;
mod unasked;

/// The head with a line above its test: `planted` is then on line 5.
fn marked(line: &str) -> String {
    HEAD.replace("#[test]", &format!("{line}\n#[test]"))
}

/// The machine whose change leaves `head`, enforcing.
fn enforcing(rules: &str, head: &str) -> Far {
    Far::changed(rules, head).later(|fake| fake.with_var("IMPORTA_SEMANTIC", "enforce"))
}

/// A unit that also fires on the base's text is inherited, and never fails
/// the run.
///
/// Scenario: a change's one test fires at 86%, and the test of the same
/// name fires at 90% on the base's text of the file; the run enforces.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - a note shows the finding as inherited from `main`;
/// - the rule's count is asked 1, broken 0, dismissed 0, inherited 1.
#[test]
fn a_unit_that_also_fires_on_the_base_s_text_is_inherited() {
    let far = enforcing(RULE, HEAD)
        .scanning("The head.", planted(0.86))
        .scanning("The base.", planted(0.90));

    let run = ran("semantic", &far);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
    let notes = notes(&run);
    assert!(
        notes.contains(&format!("inherited from `main`: {FINDING}").as_str()),
        "{notes:?}"
    );
    assert!(
        notes.contains(&"`TEST-005.outcomes`: asked 1, broken 0, dismissed 0, inherited 1."),
        "{notes:?}"
    );
}

/// A unit that the base does not hold is the change's own, and the base is
/// not asked.
///
/// Scenario: the members are two bases. In the first the base holds the
/// file, and its text has a test of another name that fires at 90%. In the
/// second the base holds no such file. In each, the change's test fires at
/// 86% and the run enforces.
///
/// Expected behavior:
/// - each prints the finding, and exits 1;
/// - the first starts two scans, the head's and the base's;
/// - the second starts one, the head's alone.
#[test]
fn a_unit_that_the_base_does_not_hold_is_the_change_s_own() {
    let other = exits(
        0,
        &report(PATH, &[("TEST-005.outcomes", 1, &[("another", 4, 0.90)])]),
    );
    let renamed = enforcing(RULE, HEAD)
        .scanning("The head.", planted(0.86))
        .scanning("The base.", other);
    let added = enforcing(RULE, HEAD)
        .later(|fake| fake.answering("git ls-tree", exits(0, "")))
        .scanning("The head.", planted(0.86));

    for (far, scans) in [(renamed, 2), (added, 1)] {
        let run = ran("semantic", &far);

        assert_eq!(run.out, [FINDING], "{scans}");
        assert_eq!(run.exit, Exit::Findings, "{scans}");
        assert_eq!(far.scans(), scans);
    }
}

/// A dismissal with a reason takes its unit away, and is counted.
///
/// Scenario: a change's one test fires at 86%, under a line
/// `// perch: ignore[TEST-005.outcomes] -- the body asserts through a helper`
/// that stands above its attribute; the run enforces.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - a note shows the finding, on line 5, as dismissed, with the reason;
/// - the rule's count is asked 1, broken 0, dismissed 1, inherited 0;
/// - the base is not asked: one scan is started.
#[test]
fn a_dismissal_with_a_reason_takes_its_unit_away_and_is_counted() {
    let head = marked("// perch: ignore[TEST-005.outcomes] -- the body asserts through a helper");
    let far = enforcing(RULE, &head).scanning(
        "The head.",
        exits(
            0,
            &report(PATH, &[("TEST-005.outcomes", 1, &[("planted", 5, 0.86)])]),
        ),
    );

    let run = ran("semantic", &far);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
    let notes = notes(&run);
    assert!(
        notes.contains(
            &format!(
                "dismissed, since \"the body asserts through a helper\": {}",
                FINDING.replace("lib.rs:4:", "lib.rs:5:")
            )
            .as_str()
        ),
        "{notes:?}"
    );
    assert!(
        notes.contains(&"`TEST-005.outcomes`: asked 1, broken 0, dismissed 1, inherited 0."),
        "{notes:?}"
    );
    assert_eq!(far.scans(), 1);
}

/// A dismissal that dismisses nothing is a finding of the command's own.
///
/// Scenario: the members are three lines above the change's one test, on
/// line 3, the test then on line 5: a dismissal of the rule with no reason,
/// where the test fires at 86%; the same dismissal with no reason, where
/// the test is quiet at 20%; and a dismissal, with a reason, of
/// `NO-SUCH-RULE`, where the test is quiet. The run enforces.
///
/// Expected behavior:
/// - the first prints the dismissal's finding on line 3, that it gives no
///   reason and dismisses nothing, and the unit's own finding on line 5;
/// - the second prints the same finding on line 3, alone: no asking gives
///   a dismissal its reason;
/// - the third prints one finding on line 3, that the dismissal names no
///   rule that the file is put to;
/// - each exits 1.
#[test]
fn a_dismissal_that_dismisses_nothing_is_a_finding_of_the_command_s_own() {
    let answered = |sure: f64| {
        exits(
            0,
            &report(PATH, &[("TEST-005.outcomes", 1, &[("planted", 5, sure)])]),
        )
    };
    let members = [
        (
            "// perch: ignore[TEST-005.outcomes]",
            0.86,
            vec![
                "[semantic] crates/a/src/lib.rs:3: The dismissal of `TEST-005.outcomes` gives no reason, and dismisses nothing. — fix: Write the reason after ` -- `, as `// perch: ignore[TEST-005.outcomes] -- <why>`, or remove the line.".to_owned(),
                FINDING.replace("lib.rs:4:", "lib.rs:5:"),
            ],
        ),
        (
            "// perch: ignore[TEST-005.outcomes]",
            0.20,
            vec!["[semantic] crates/a/src/lib.rs:3: The dismissal of `TEST-005.outcomes` gives no reason, and dismisses nothing. — fix: Write the reason after ` -- `, as `// perch: ignore[TEST-005.outcomes] -- <why>`, or remove the line.".to_owned()],
        ),
        (
            "// perch: ignore[NO-SUCH-RULE] -- a rule that was renamed",
            0.20,
            vec!["[semantic] crates/a/src/lib.rs:3: The dismissal names `NO-SUCH-RULE`, which is no rule that the file is put to. — fix: Name a rule of `.perch/rules/` that covers the file, or remove the line.".to_owned()],
        ),
    ];
    for (line, sure, printed) in members {
        let far = enforcing(RULE, &marked(line)).scanning("The head.", answered(sure));

        let run = ran("semantic", &far);

        assert_eq!(run.out, printed, "{line}");
        assert_eq!(run.exit, Exit::Findings, "{line}");
    }
}

/// A rule of whole files is dismissed in the file's opening lines.
///
/// Scenario: a rule of files fires at 81% on a change's file, whose first
/// line is its licence and whose second is a dismissal of the rule with a
/// reason, before the first blank line; the run enforces.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - the rule's count is asked 1, broken 0, dismissed 1, inherited 0.
#[test]
fn a_rule_of_whole_files_is_dismissed_in_the_file_s_opening_lines() {
    let rule = "- name: LAYER-API\n  where: \"crates/**/*.rs\"\n  each: file\n  min: 70\n  gate: true\n  ensure: A face adapts and never decides.\n";
    let head = "// The head.\n// perch: ignore[LAYER-API] -- the one place that orders the leaves\n\nfn first() {}\n";
    let far = enforcing(rule, head).scanning(
        "The head.",
        exits(0, &report(PATH, &[("LAYER-API", 1, &[(PATH, 1, 0.81)])])),
    );

    let run = ran("semantic", &far);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
    let notes = notes(&run);
    assert!(
        notes.contains(&"`LAYER-API`: asked 1, broken 0, dismissed 1, inherited 0."),
        "{notes:?}"
    );
}

/// A rule that one run puts to more than 400 units is a finding of the
/// command's own.
///
/// Scenario: the members are two reports for the scan of a change's one
/// file: perch read 400 units under the rule, the cap itself, and 401,
/// just past it; none of them fires. The run enforces.
///
/// Expected behavior:
/// - at 400 nothing is printed, and the exit is 0;
/// - at 401 one finding of `semantic` is printed, at the rule's line in
///   its file, which names the rule, the 401 units and the cap of 400,
///   and the exit is 1.
#[test]
fn a_rule_put_to_more_than_400_units_in_one_run_is_a_finding() {
    for (read, printed) in [
        (400, Vec::new()),
        (
            401,
            vec!["[semantic] .perch/rules/tests.yaml:1: The rule `TEST-005.outcomes` was put to 401 units in one run, and a rule reads 400 at most. — fix: Narrow the rule's `where`, or give it an `except`, so that one change puts fewer units to it.".to_owned()],
        ),
    ] {
        let far = enforcing(RULE, HEAD).scanning(
            "The head.",
            exits(0, &report(PATH, &[("TEST-005.outcomes", read, &[])])),
        );

        let run = ran("semantic", &far);

        let exit = if printed.is_empty() { Exit::Clean } else { Exit::Findings };
        assert_eq!(run.out, printed, "{read}");
        assert_eq!(run.exit, exit, "{read}");
    }
}

/// A path that the change deleted, a path outside every rule, and a path
/// of a spared folder are put to no rule.
///
/// Scenario: a change deletes a Rust file of `crates/`, and edits a
/// document that the rule's `where` does not cover, a Rust file under
/// `upstream/` and one under `.perch/`; the stand-in rule covers
/// `crates/**/*.rs`, and a second rule covers every path.
///
/// Expected behavior:
/// - the exit is 0, and nothing is printed;
/// - a note counts 4 paths, and 1 file put to a rule: the document,
///   which the second rule covers;
/// - one scan is started, of the document.
#[test]
fn a_deleted_path_an_uncovered_path_and_a_spared_folder_are_put_to_no_rule() {
    let every = "- name: EVERY-PATH\n  each: file\n  min: 70\n  gate: true\n  ensure: It holds.\n";
    let far = Far::on(
        Fake::clean()
            .with_var("PERCH_BASE_URL", "https://far.example/systemone")
            .in_git(
                "D\0crates/a/src/gone.rs\0M\0docs/page.md\0M\0upstream/copy/src/lib.rs\0M\0.perch/notes.rs\0",
                "",
            )
            .with_file(RULES, &format!("{RULE}{every}"))
            .with_file("/r/crates/a/src/gone.rs", "// Gone.\n")
            .with_file("/r/docs/page.md", "A page.\n")
            .with_file("/r/upstream/copy/src/lib.rs", "// A copy.\n")
            .with_file("/r/.perch/notes.rs", "// Notes.\n"),
    );

    let run = ran("semantic", &far);

    assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0));
    let notes = notes(&run);
    assert!(
        notes.contains(
            &"the change against `main`, from `0123456789ab`, holds 4 path(s), and puts 1 file(s) to a rule."
        ),
        "{notes:?}"
    );
    assert_eq!(
        far.fake.lines(" scan "),
        far.fake.lines(" scan docs/page.md ")
    );
    assert_eq!(far.scans(), 1);
}

/// A rule file with a key that the tool does not read is a finding, and
/// its rule is put to nothing.
///
/// Scenario: the stand-in rule gains the key `severity: high` on line 8,
/// and a change edits a file that it would cover. The members are the two
/// modes.
///
/// Expected behavior:
/// - each prints one finding of `semantic` at line 8 of the rule file;
/// - no scan is started;
/// - each exits 1: the fault is the tree's, whatever the mode.
#[test]
fn a_rule_file_with_an_unknown_key_is_a_finding_and_its_rule_is_put_to_nothing() {
    let rules = format!("{RULE}  severity: high\n");
    for mode in ["enforce", "report"] {
        let far = Far::changed(&rules, HEAD)
            .later(|fake| fake.with_var("IMPORTA_SEMANTIC", mode))
            .scanning("The head.", planted(0.86));

        let run = ran("semantic", &far);

        assert_eq!(
            heads(&run.out),
            ["[semantic] .perch/rules/tests.yaml:8"],
            "{mode}"
        );
        assert_eq!(far.scans(), 0, "{mode}");
        assert_eq!(run.exit, Exit::Findings, "{mode}");
    }
}

/// A rule stated in two files is a finding, and a file that is no rule
/// file is not read as one.
///
/// Scenario: `.perch/rules/` holds the stand-in rule in `a.yaml` and again
/// in `b.yaml`, and the cases' file, `cases.toml`, beside them; a change's
/// one test fires at 86%, and the run enforces.
///
/// Expected behavior:
/// - the second statement is a finding of `semantic` at line 1 of
///   `b.yaml`, which names the first;
/// - the rule's own finding is printed after it, and nothing is found in
///   `cases.toml`: the two lines are all that is printed;
/// - two scans of the file are started, the head's and the base's: the
///   rule is put to the file as one rule.
#[test]
fn a_rule_stated_in_two_files_is_a_finding() {
    let far = enforcing("", HEAD)
        .later(|fake| {
            fake.with_file("/r/.perch/rules/a.yaml", RULE)
                .with_file("/r/.perch/rules/b.yaml", RULE)
                .with_file("/r/.perch/rules/cases.toml", "[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::planted\"\nexpect = \"quiet\"\nwhy = \"w\"\n")
        })
        .scanning("The head.", planted(0.86));

    let run = ran("semantic", &far);

    assert_eq!(
        run.out,
        [
            "[semantic] .perch/rules/b.yaml:1: The rule `TEST-005.outcomes` is stated a second time: `.perch/rules/a.yaml` states it at line 1. — fix: Give the rule an id of its own, or remove one of the two.",
            FINDING,
        ]
    );
    assert_eq!(far.fake.lines(" scan crates/a/src/lib.rs ").len(), 2);
}

/// A rule's document that is not there is a finding, named by its path or
/// by a file's name.
///
/// Scenario: the members are two rules over a change's one file: one
/// sends `docs/guide.md`, a path from the root where no file is; the other
/// sends `NOTES.md`, a file's name, and no folder above the file holds
/// one. The run enforces.
///
/// Expected behavior:
/// - the first prints one finding of `semantic` at the line of the rule's
///   `context`, line 4, which names the document, and exits 1;
/// - the second prints one at the same line, that no folder above the
///   change's file, a tracked file that the rule covers, holds a
///   `NOTES.md`, and exits 1;
/// - neither starts a scan.
#[test]
fn a_named_document_that_is_not_there_is_a_finding() {
    let named = RULE.replace("  each: test\n", "  each: test\n  context: docs/guide.md\n");
    let nearest = RULE.replace("  each: test\n", "  each: test\n  context: NOTES.md\n");
    let members = [
        (
            named,
            vec!["[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` sends the document `docs/guide.md` with each unit, and no such file is in the tree. — fix: Set the rule's `context` to a path from the root that is a file of the tree, or to a file's name.".to_owned()],
            Exit::Findings,
        ),
        (
            nearest,
            vec!["[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` sends the nearest `NOTES.md` with each unit, and no folder above `crates/a/src/lib.rs`, a tracked file that the rule covers, holds one: the rule is not put to it. — fix: Set the rule's `context` to a path from the root that is a file of the tree, add a file of that name above each such file, or spare them with the rule's `except`.".to_owned()],
            Exit::Findings,
        ),
    ];
    for (rules, printed, exit) in members {
        let far = enforcing(&rules, HEAD).scanning("The head.", planted(0.86));

        let run = ran("semantic", &far);

        assert_eq!(run.out, printed);
        assert_eq!(run.exit, exit);
        assert_eq!(far.scans(), 0);
    }
}
