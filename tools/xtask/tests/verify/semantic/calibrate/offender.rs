// SPDX-License-Identifier: MIT OR Apache-2.0
//! A rule with no labelled case is held to its offender: a text planted
//! where the rule reaches, which must fire by two answers of three.

use xtask::finding::Exit;

use super::{HUB, HUB_RULE, OFFENDER, PLANTED, measuring};
use crate::fake::{Answer, exits};
use crate::semantic::far::{Far, ran, report};

/// The answer of a scan that gives the file at `path` `sure` under the
/// rule over the hub's language.
fn given(path: &str, sure: f64) -> Answer {
    exits(
        0,
        &report(path, &[("LANG-001.tools", 1, &[(path, 1, sure)])]),
    )
}

/// The machine with the rule over the hub's language in force, its hub,
/// one honest file that the rule covers, and `cases` as the file of the
/// cases.
fn hubbed(cases: &str) -> Far {
    measuring(HUB_RULE, cases).later(|fake| {
        fake.with_file("/r/tools/AGENTS.md", HUB)
            .with_file("/r/tools/xtask/src/one.rs", "// One.\n")
            .answering("git ls-files -z", exits(0, "tools/xtask/src/one.rs\0"))
    })
}

/// A planted offender that goes quiet is a finding at its line.
///
/// Scenario: a rule of whole files sends a hub and has no labelled case;
/// one text is planted where it reaches, on line 1 of the file of the
/// cases. The members are two runs of answers to the planted text's three
/// scans: 81%, 12% and 9%, and 81%, 74% and 12%. The tree's one honest
/// file is quiet.
///
/// Expected behavior:
/// - the first prints one finding under the rule's id, at line 1 of the
///   file of the cases, with the three answers, and exits 1;
/// - the second prints nothing, and exits 0.
#[test]
fn a_planted_offender_that_goes_quiet_is_a_finding_at_its_line() {
    let turns = |sure: [f64; 3]| sure.iter().map(|sure| given(PLANTED, *sure)).collect();
    let quiet = hubbed(OFFENDER).scanning_in_turn("Planted.", turns([0.81, 0.12, 0.09]));
    let fires = hubbed(OFFENDER).scanning_in_turn("Planted.", turns([0.81, 0.74, 0.12]));

    let (gone, held) = (
        ran("semantic --calibrate", &quiet),
        ran("semantic --calibrate", &fires),
    );

    assert_eq!(
        gone.out,
        [
            "[LANG-001.tools] .perch/rules/cases.toml:1: The text planted at `tools/xtask/src/planted.rs` is the offender of the rule `LANG-001.tools`, which has no labelled case, and the model is 81%, 12%, 9% sure that it breaks the rule, whose floor is 70%: fewer than 2 of the 3 answers fire. — fix: Reword the rule's `ensure` until its offender fires, or plant a text that breaks the rule; the floor is never moved to pass, and no planted text is removed for its answer."
        ]
    );
    assert_eq!(gone.exit, Exit::Findings);
    assert_eq!((held.out.len(), held.exit), (0, Exit::Clean));
}

/// A rule with no case and no offender is a finding, before anything is
/// asked.
///
/// Scenario: the same rule has no labelled case, and no text is planted
/// where it reaches.
///
/// Expected behavior:
/// - one finding of `semantic` is printed at the rule's line, that
///   nothing measures that the rule fires;
/// - the exit is 1.
#[test]
fn a_rule_with_no_case_and_no_offender_is_a_finding() {
    let far = hubbed("");

    let run = ran("semantic --calibrate", &far);

    assert_eq!(
        run.out,
        [
            "[semantic] .perch/rules/tests.yaml:1: The rule `LANG-001.tools` has no labelled case, and no planted text stands where it reaches, so nothing measures that it fires. — fix: Plant an offender of the rule in `.perch/rules/cases.toml`, at a path that the rule covers."
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// A tracked file that is a link is never read through by a rule with no
/// case.
///
/// Scenario: the rule over the hub's language covers two tracked files,
/// of which one is a symbolic link on the machine, and would read were the
/// link followed; the rule's offender is planted, and is given 90% each
/// time.
///
/// Expected behavior:
/// - six scans are started: the honest file and the planted text, three
///   times each;
/// - no scan is of the link;
/// - the exit is 0.
#[test]
fn a_tracked_file_that_is_a_link_is_never_read_through_by_a_rule_with_no_case() {
    let linked = "tools/xtask/src/linked.rs";
    let far = hubbed(OFFENDER)
        .later(|fake| {
            fake.with_file(&format!("/r/{linked}"), "// Linked.\n")
                .linking(&format!("/r/{linked}"))
                .answering(
                    "git ls-files -z",
                    exits(0, &format!("tools/xtask/src/one.rs\0{linked}\0")),
                )
        })
        .scanning("Planted.", given(PLANTED, 0.9));

    let run = ran("semantic --calibrate", &far);

    assert_eq!(far.scans(), 6);
    let of_the_link = far.fake.lines(&format!(" scan {linked} "));
    assert_eq!(of_the_link, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
}
