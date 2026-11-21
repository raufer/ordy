// SPDX-License-Identifier: MIT OR Apache-2.0
//! A labelled case that names what is not there is told whenever the
//! cases are read: by a change's run, with no far side, as by a
//! measurement.

use xtask::finding::Exit;

use crate::fake::{Fake, tool_lines};
use crate::semantic::far::{ENDPOINT, Far, PATH, RULE, RULES, ran};

/// The file of the labelled cases.
const CASES: &str = "/r/.perch/rules/cases.toml";

/// The file that the stand-in case points into: two tests.
const SAMPLE: &str = "// The sample.\n\n#[test]\nfn honest() {}\n\n#[test]\nfn hollow() {}\n";

/// One case of the stand-in rule, on line 1: `hollow` must fire.
const CASE: &str = "[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::hollow\"\nexpect = \"fire\"\nwhy = \"its list names an outcome that nothing asserts\"\n";

/// A planted text and a case of the stand-in rule on it, which reads: the
/// rule is measured by it, whatever becomes of the case under test.
const KEPT: &str = "\n[[planted]]\npath = \"planted/kept.rs\"\ntext = '''\n#[test]\nfn kept() {}\n'''\n\n[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"planted/kept.rs::kept\"\nexpect = \"quiet\"\nwhy = \"its list and its body agree\"\n";

/// The machine with `rules` in force, `cases` labelled, with [`KEPT`]
/// after them, and the sample where the stand-in case points, whose
/// change edits a page that no rule covers; no endpoint is named.
fn labelled(rules: &str, cases: &str) -> Fake {
    Fake::clean()
        .in_git("M\0docs/page.md\0", "")
        .with_file(RULES, rules)
        .with_file(CASES, &format!("{cases}{KEPT}"))
        .with_file("/r/docs/page.md", "A page.\n")
        .with_file(&format!("/r/{PATH}"), SAMPLE)
}

/// A case that names what is not there is a finding in a change's run.
///
/// Scenario: the change edits a page that no rule covers, and no endpoint
/// is named. The members are seven files whose first case, on line 1, is
/// the one under test, before a case of the rule that reads: one
/// that names a rule which the rule files do not hold; one whose file is
/// not in the tree; one whose file is a link on the machine; one whose
/// unit its file does not open; one that names no unit, for a rule of
/// tests; one whose `expect` is neither word; and the stand-in case as it
/// is.
///
/// Expected behavior:
/// - each of the first six prints one finding of `semantic` at line 1 of
///   the file of the cases, which says what is not there, and exits 1;
/// - the last prints nothing, and exits 0;
/// - no member starts a scan, and none fails a tool: nothing is asked.
#[test]
fn a_case_that_names_what_is_not_there_is_a_finding_in_a_change_s_run() {
    let with = |from: &str, to: &str| CASE.replace(from, to);
    let members = [
        (
            with("TEST-005.outcomes", "NO-SUCH-RULE"),
            false,
            "The case names the rule `NO-SUCH-RULE`, which `.perch/rules/` does not hold.",
        ),
        (
            with("src/lib.rs", "src/nope.rs"),
            false,
            "The case's file, `crates/a/src/nope.rs`, is no planted text and no file of the tree that reads as text.",
        ),
        (
            CASE.to_owned(),
            true,
            "The case's file, `crates/a/src/lib.rs`, is a link, and a link is never read through.",
        ),
        (
            with("::hollow", "::absent"),
            false,
            "The case's target names `absent`, and `crates/a/src/lib.rs` opens no function of that name.",
        ),
        (
            with("::hollow", ""),
            false,
            "The case's target names no unit, and the rule `TEST-005.outcomes` is asked of each test: the target is `<file>::<unit>`.",
        ),
        (
            with("\"fire\"", "\"maybe\""),
            false,
            "A case states `expect` as `maybe`, which is neither `fire` nor `quiet`.",
        ),
        (CASE.to_owned(), false, ""),
    ];
    for (cases, linked, said) in members {
        let fake = labelled(RULE, &cases);
        let far = Far::on(if linked {
            fake.linking(&format!("/r/{PATH}"))
        } else {
            fake
        });

        let run = ran("semantic", &far);

        let opens = format!("[semantic] .perch/rules/cases.toml:1: {said} — fix: ");
        if said.is_empty() {
            assert_eq!((run.out.len(), run.exit), (0, Exit::Clean), "{cases}");
        } else {
            assert_eq!(run.out.len(), 1, "{cases}: {:?}", run.out);
            assert!(run.out[0].starts_with(&opens), "{cases}: {}", run.out[0]);
            assert_eq!(run.exit, Exit::Findings, "{cases}");
        }
        assert_eq!(far.scans(), 0, "{cases}");
        assert_eq!(tool_lines(&run.err), Vec::<&str>::new(), "{cases}");
    }
}

/// The cases of a rule with a fault of its own are left to the rule's
/// finding.
///
/// Scenario: the stand-in case names the stand-in rule. The members are
/// two rule files: one whose rule states a floor of 40, a fault at line 4;
/// and one that is not YAML. The change edits a page that no rule covers.
///
/// Expected behavior:
/// - the first prints one finding, of the rule's floor, at line 4 of the
///   rule file;
/// - the second prints one, at line 1 of the rule file, that it is not
///   YAML;
/// - neither prints a finding at the case, and each exits 1.
#[test]
fn the_cases_of_a_rule_with_a_fault_of_its_own_are_left_to_the_rule_s_finding() {
    let low = RULE.replace("min: 70", "min: 40");
    let members = [
        (
            low.as_str(),
            "[semantic] .perch/rules/tests.yaml:4: The rule `TEST-005.outcomes` states `min` as `40`",
        ),
        (
            "- name: [\n",
            "[semantic] .perch/rules/tests.yaml:1: The file is not YAML that reads as a list of rules",
        ),
    ];
    for (rules, opens) in members {
        let far = Far::on(labelled(rules, CASE).with_var("PERCH_BASE_URL", ENDPOINT));

        let run = ran("semantic", &far);

        assert_eq!(run.out.len(), 1, "{rules}: {:?}", run.out);
        assert!(run.out[0].starts_with(opens), "{rules}: {}", run.out[0]);
        assert_eq!(run.exit, Exit::Findings, "{rules}");
    }
}

/// A measurement with no endpoint still says which case names what is not
/// there.
///
/// Scenario: the stand-in case names a test that its file does not open,
/// and no endpoint is named.
///
/// Expected behavior:
/// - one finding of `semantic` is printed at the case's line, that the
///   file opens no function of that name;
/// - the one failed tool is perch, which has no endpoint to ask;
/// - the exit is 1: a finding outranks a failed tool.
#[test]
fn a_measurement_with_no_endpoint_still_says_which_case_names_what_is_not_there() {
    let far = Far::on(labelled(RULE, &CASE.replace("::hollow", "::absent")));

    let run = ran("semantic --calibrate", &far);

    assert_eq!(run.out.len(), 1, "{:?}", run.out);
    assert!(run.out[0].starts_with(
        "[semantic] .perch/rules/cases.toml:1: The case's target names `absent`, and `crates/a/src/lib.rs` opens no function of that name."
    ));
    let failed = tool_lines(&run.err);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].starts_with("tool `perch` failed: `PERCH_BASE_URL` is not set"));
    assert_eq!(run.exit, Exit::Findings);
}
