// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command's own findings, which are faults of the tree that a machine
//! knows: each fails a run under either mode.

use xtask::finding::Exit;

use crate::fake::exits;
use crate::semantic::far::{Far, HEAD, PATH, RULE, notes, ran, report};

/// A finding of the command's own fails a run under either mode.
///
/// Scenario: the members are six changes, each with one fault of the tree
/// that the command itself finds, and each run in report mode, the
/// variable unset, and again under `enforce`: a rule file with a key that
/// the tool does not read; a dismissal with no reason, above a test that
/// fires; a dismissal with no reason above a test that is quiet; a
/// dismissal of a rule that the tree does not hold; a rule whose named
/// document is not in the tree; and a rule that the run puts to 401 units.
///
/// Expected behavior:
/// - each run exits 1;
/// - each prints a finding of `semantic`;
/// - no note of a run says that what the model found does not fail it,
///   but for the one run in report mode where the model also found
///   something: the dismissal with no reason, whose test fires.
#[test]
fn a_finding_of_the_command_s_own_fails_a_run_under_either_mode() {
    let marked = |line: &str| HEAD.replace("#[test]", &format!("{line}\n#[test]"));
    let answered = |read: u32, sure: f64| {
        let units: [(&str, u32, f64); 1] = [("planted", 5, sure)];
        exits(0, &report(PATH, &[("TEST-005.outcomes", read, &units)]))
    };
    let documented = RULE.replace("  each: test\n", "  each: test\n  context: docs/guide.md\n");
    let members = [
        (
            "an unknown key",
            format!("{RULE}  severity: high\n"),
            HEAD.to_owned(),
            answered(1, 0.20),
        ),
        (
            "a dismissal with no reason",
            RULE.to_owned(),
            marked("// perch: ignore[TEST-005.outcomes]"),
            answered(1, 0.86),
        ),
        (
            "a dismissal with no reason where the rule is quiet",
            RULE.to_owned(),
            marked("// perch: ignore[TEST-005.outcomes]"),
            answered(1, 0.20),
        ),
        (
            "a dismissal of no rule",
            RULE.to_owned(),
            marked("// perch: ignore[NO-SUCH-RULE] -- a rule that was renamed"),
            answered(1, 0.20),
        ),
        (
            "a named document that is not there",
            documented,
            HEAD.to_owned(),
            answered(1, 0.20),
        ),
        (
            "a rule past its cap",
            RULE.to_owned(),
            HEAD.to_owned(),
            answered(401, 0.20),
        ),
    ];
    for (what, rules, head, answer) in members {
        for mode in [None, Some("enforce")] {
            let far = Far::changed(&rules, &head)
                .later(|fake| match mode {
                    Some(mode) => fake.with_var("IMPORTA_SEMANTIC", mode),
                    None => fake,
                })
                .scanning("The head.", answer.clone());

            let run = ran("semantic", &far);

            assert_eq!(
                (run.exit, run.exit.code()),
                (Exit::Findings, 1),
                "{what}, {mode:?}"
            );
            assert!(
                run.out.iter().any(|line| line.starts_with("[semantic] ")),
                "{what}, {mode:?}: {:?}",
                run.out
            );
            let softened = notes(&run)
                .iter()
                .any(|note| note.ends_with("does not fail the run."));
            let model_found = what == "a dismissal with no reason";
            assert_eq!(softened, mode.is_none() && model_found, "{what}, {mode:?}");
        }
    }
}
