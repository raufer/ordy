// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which of the units that fire a change inherited: as many of a name as
//! fire at the base under the same rule, in the order they stand.

use xtask::finding::Exit;

use super::enforcing;
use crate::fake::exits;
use crate::semantic::far::{FINDING, HEAD, PATH, RULE, Unit, notes, planted, ran, report};

/// What perch answers of a file under the stand-in rule: `units`.
fn answered(units: &[Unit<'_>]) -> crate::fake::Answer {
    let read = u32::try_from(units.len()).unwrap_or(u32::MAX);
    exits(0, &report(PATH, &[("TEST-005.outcomes", read, units)]))
}

/// The finding of a test `works` on `line` at `sure` percent.
fn works(line: u32, sure: u32) -> String {
    FINDING
        .replace("lib.rs:4:", &format!("lib.rs:{line}:"))
        .replace("86% sure", &format!("{sure}% sure"))
        .replace("`planted`", "`works`")
}

/// At most as many units of a name are inherited as fire at the base.
///
/// Scenario: a change leaves two tests named `works` in one file, the
/// first on line 4 and a second, in a `mod` of its own, on line 8; both
/// fire, at 86% and at 88%. The members are two bases: one whose text
/// holds one test of that name, which fires, and one whose text holds two,
/// which both fire. The run enforces.
///
/// Expected behavior:
/// - against the base with one, the test on line 4 is inherited, the test
///   on line 8 is printed as a finding, and the exit is 1;
/// - its count is asked 2, broken 1, dismissed 0, inherited 1;
/// - against the base with two, nothing is printed, both are inherited,
///   and the exit is 0.
#[test]
fn at_most_as_many_units_of_a_name_are_inherited_as_fire_at_the_base() {
    let twice =
        "// The head.\n\n#[test]\nfn works() {}\n\nmod b {\n    #[test]\n    fn works() {}\n}\n";
    let head = answered(&[("works", 4, 0.86), ("works", 8, 0.88)]);
    let one = enforcing(RULE, twice)
        .scanning("The head.", head.clone())
        .scanning("The base.", answered(&[("works", 4, 0.90)]));
    let two = enforcing(RULE, twice).scanning("The head.", head).scanning(
        "The base.",
        answered(&[("works", 4, 0.90), ("works", 8, 0.91)]),
    );

    let (first, second) = (ran("semantic", &one), ran("semantic", &two));

    assert_eq!(first.out, [works(8, 88)]);
    assert_eq!(first.exit, Exit::Findings);
    let said = notes(&first);
    assert!(
        said.contains(&format!("inherited from `main`: {}", works(4, 86)).as_str()),
        "{said:?}"
    );
    assert!(
        said.contains(&"`TEST-005.outcomes`: asked 2, broken 1, dismissed 0, inherited 1."),
        "{said:?}"
    );
    assert_eq!((second.out.len(), second.exit), (0, Exit::Clean));
    let said = notes(&second);
    assert!(
        said.contains(&"`TEST-005.outcomes`: asked 2, broken 0, dismissed 0, inherited 2."),
        "{said:?}"
    );
}

/// A unit that is quiet at the base is not inherited.
///
/// Scenario: a change's one test fires at 86% under a floor of 70. The
/// members are two answers for the test of the same name on the base's
/// text: 70%, the floor itself, at which nothing fires, and 70.01%, just
/// past it. The run enforces.
///
/// Expected behavior:
/// - at 70% the finding is printed, and the exit is 1;
/// - at 70.01% nothing is printed, and the exit is 0.
#[test]
fn a_unit_that_is_quiet_at_the_base_is_not_inherited() {
    for (base, printed, exit) in [
        (0.70, vec![FINDING.to_owned()], Exit::Findings),
        (0.7001, Vec::new(), Exit::Clean),
    ] {
        let far = enforcing(RULE, HEAD)
            .scanning("The head.", planted(0.86))
            .scanning("The base.", planted(base));

        let run = ran("semantic", &far);

        assert_eq!(run.out, printed, "{base}");
        assert_eq!(run.exit, exit, "{base}");
    }
}

/// A unit is inherited under the rule that fires at the base, and under no
/// other.
///
/// Scenario: two rules of tests cover a change's file, the stand-in rule
/// and `OTHER-RULE`, and its one test fires under both, at 86% and at 81%.
/// On the base's text the test of the same name is quiet under the
/// stand-in rule, at 20%, and fires under `OTHER-RULE`, at 90%. The run
/// enforces.
///
/// Expected behavior:
/// - the finding of the stand-in rule is printed, alone, and the exit is 1;
/// - the count of the stand-in rule is broken 1, inherited 0;
/// - the count of `OTHER-RULE` is broken 0, inherited 1.
#[test]
fn a_unit_is_inherited_under_the_rule_that_fires_at_the_base_and_under_no_other() {
    let other = RULE.replace("TEST-005.outcomes", "OTHER-RULE");
    let both = |first: f64, second: f64| {
        exits(
            0,
            &report(
                PATH,
                &[
                    ("TEST-005.outcomes", 1, &[("planted", 4, first)]),
                    ("OTHER-RULE", 1, &[("planted", 4, second)]),
                ],
            ),
        )
    };
    let far = enforcing(&format!("{RULE}{other}"), HEAD)
        .scanning("The head.", both(0.86, 0.81))
        .scanning("The base.", both(0.20, 0.90));

    let run = ran("semantic", &far);

    assert_eq!(run.out, [FINDING]);
    assert_eq!(run.exit, Exit::Findings);
    let said = notes(&run);
    assert!(
        said.contains(&"`TEST-005.outcomes`: asked 1, broken 1, dismissed 0, inherited 0."),
        "{said:?}"
    );
    assert!(
        said.contains(&"`OTHER-RULE`: asked 1, broken 0, dismissed 0, inherited 1."),
        "{said:?}"
    );
}

/// A dismissed unit is counted against the base's count, wherever it
/// stands.
///
/// Scenario: a change leaves two tests named `works`, on lines 5 and 9, in
/// each of two files; both fire, and one of them has a dismissal with a
/// reason directly above it: in the first file the one on line 5, in the
/// second the one on line 9, the other test then on line 4. On the base's
/// text one test of that name fires. The run enforces.
///
/// Expected behavior:
/// - in the first, the test on line 9 is printed as a finding, and the
///   exit is 1: the one unit that the base accounts for is the one that the
///   dismissal took;
/// - in the second, the test on line 4, which stands above the dismissed
///   one, is printed as a finding, and the exit is 1;
/// - the count of each is asked 2, broken 1, dismissed 1, inherited 0.
#[test]
fn a_dismissed_unit_is_counted_against_the_base_s_count_wherever_it_stands() {
    let above = "// The head.\n\n// perch: ignore[TEST-005.outcomes] -- its list names a guard\n#[test]\nfn works() {}\n\nmod b {\n    #[test]\n    fn works() {}\n}\n";
    let below = "// The head.\n\n#[test]\nfn works() {}\n\nmod b {\n    // perch: ignore[TEST-005.outcomes] -- its list names a guard\n    #[test]\n    fn works() {}\n}\n";
    for (head, lines, printed) in [(above, (5, 9), works(9, 88)), (below, (4, 9), works(4, 86))] {
        let far = enforcing(RULE, head)
            .scanning(
                "The head.",
                answered(&[("works", lines.0, 0.86), ("works", lines.1, 0.88)]),
            )
            .scanning("The base.", answered(&[("works", 4, 0.90)]));

        let run = ran("semantic", &far);

        assert_eq!(run.out, [printed], "{lines:?}");
        assert_eq!(run.exit, Exit::Findings, "{lines:?}");
        let said = notes(&run);
        assert!(
            said.contains(&"`TEST-005.outcomes`: asked 2, broken 1, dismissed 1, inherited 0."),
            "{lines:?}: {said:?}"
        );
    }
}
