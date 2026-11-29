// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where rules stand: in the `.yaml` files directly under `.perch/rules/`,
//! read as YAML. A rule that perch would read from anywhere else is a
//! finding, and a rule with a fault is put to nothing.

use xtask::finding::Exit;

use crate::fake::Fake;
use crate::semantic::far::{FINDING, Far, HEAD, RULE, RULES, planted, ran};

/// A rule that only perch would read, of another id than the stand-in's.
const STRAY: &str = "- name: STRAY-RULE\n  min: 70\n  gate: true\n  ensure: It holds.\n";

/// What every finding of a rule that only perch would read tells the
/// reader.
const MOVE: &str = "which perch reads and the tool does not: a rule stated there would be put to nothing. — fix: Move each rule to a `.yaml` file directly under `.perch/rules/`, where the tool reads it.";

/// The machine whose change edits one file under the stand-in rule, with
/// `change` made to its tree.
fn beside(change: impl FnOnce(Fake) -> Fake) -> Far {
    Far::changed(RULE, HEAD).later(change)
}

/// A rule file that perch reads and the tool does not is a finding.
///
/// Scenario: beside the stand-in rule file, the members are five places
/// that hold a rule which perch would read: a `.yml` file under
/// `.perch/rules/`; a `.yaml` file in a folder under it; a `.yml` file two
/// folders under it; the root `perch.yaml`, as a list of rules; and the
/// root `perch.yaml`, with the list under `rules`. The run reports, and
/// the change's one test is quiet.
///
/// Expected behavior:
/// - each prints one finding of `semantic`, at line 1 of the file, or of
///   the folder directly under `.perch/rules/`, which says what perch
///   reads there and where to move each rule;
/// - each exits 1, though the run reports: the finding is the command's
///   own;
/// - the stand-in rule is still asked: one scan is started.
#[test]
fn a_rule_file_that_perch_reads_and_the_tool_does_not_is_a_finding() {
    let under = format!("scan_types: [lint]\nrules:\n{STRAY}");
    let members = [
        (
            "/r/.perch/rules/more.yml",
            STRAY,
            "[semantic] .perch/rules/more.yml:1: The file is a rule file by its `.yml` name,",
        ),
        (
            "/r/.perch/rules/tests/more.yaml",
            STRAY,
            "[semantic] .perch/rules/tests:1: The folder holds rule files,",
        ),
        (
            "/r/.perch/rules/a/b/more.yml",
            STRAY,
            "[semantic] .perch/rules/a:1: The folder holds rule files,",
        ),
        (
            "/r/perch.yaml",
            STRAY,
            "[semantic] perch.yaml:1: The file states rules,",
        ),
        (
            "/r/perch.yaml",
            under.as_str(),
            "[semantic] perch.yaml:1: The file states rules,",
        ),
    ];
    for (path, text, opens) in members {
        let far = beside(|fake| fake.with_file(path, text));

        let run = ran("semantic", &far);

        assert_eq!(run.out, [format!("{opens} {MOVE}")], "{path}");
        assert_eq!(run.exit, Exit::Findings, "{path}");
        assert_eq!(far.scans(), 1, "{path}");
    }
}

/// Settings that state no rule, and a folder that holds no rule file, are
/// no fault.
///
/// Scenario: beside the stand-in rule file, the tree holds a root
/// `perch.yaml` that states `scan_types` alone, a folder under
/// `.perch/rules/` that holds a document, and the file of the labelled
/// cases, with one case of the rule; the change's one test is quiet.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the exit is 0;
/// - one scan is started.
#[test]
fn settings_that_state_no_rule_and_a_folder_that_holds_no_rule_file_are_no_fault() {
    let far = beside(|fake| {
        fake.with_file("/r/perch.yaml", "# Settings.\nscan_types: [lint]\n")
            .with_file("/r/.perch/rules/notes/README.md", "Notes.\n")
            .with_file("/r/.perch/rules/cases.toml", "[[case]]\nrule = \"TEST-005.outcomes\"\ntarget = \"crates/a/src/lib.rs::planted\"\nexpect = \"quiet\"\nwhy = \"w\"\n")
    });

    let run = ran("semantic", &far);

    assert_eq!((run.out.len(), run.exit), (0, Exit::Clean));
    assert_eq!(far.scans(), 1);
}

/// A comment after a value is no part of the value.
///
/// Scenario: the stand-in rule states its `where` with a comment after
/// it, as perch's own documentation writes it, and its sentence on the
/// key's own line with a comment after it; a change's one test fires at
/// 86%, and the run enforces.
///
/// Expected behavior:
/// - the rule covers the change's file: one finding is printed, and the
///   exit is 1;
/// - the rule that the view holds states the sentence without the comment.
#[test]
fn a_comment_after_a_value_is_no_part_of_the_value() {
    let commented = "- name: TEST-005.outcomes\n  where: \"crates/**/*.rs\"   # the sources\n  each: test\n  min: 70\n  gate: true\n  ensure: Every outcome that the list names is asserted.   # never sent\n";
    let far = Far::changed(commented, HEAD)
        .later(|fake| fake.with_var("ORDY_SEMANTIC", "enforce"))
        .scanning("The head.", planted(0.86));

    let run = ran("semantic", &far);

    assert_eq!(run.out, [FINDING]);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        far.wrote(".perch/rules/asked.yaml").as_deref(),
        Some(
            "[{\"each\":\"test\",\"ensure\":\"Every outcome that the list names is asserted.\",\"gate\":false,\"name\":\"TEST-005.outcomes\",\"where\":\"crates/a/src/lib.rs\"}]\n"
        )
    );
}

/// A rule file that is not YAML holds no rule, and nothing of it is asked.
///
/// Scenario: the stand-in rule file gains a last line three spaces in,
/// `stray: line`, which is at no depth of the rule; a change's one test
/// would fire at 86%. The members are the two modes.
///
/// Expected behavior:
/// - each prints one finding of `semantic`, at line 8 of the rule file,
///   that the file is not YAML that reads as a list of rules, and exits 1;
/// - no scan is started: the rule is put to nothing.
#[test]
fn a_rule_file_that_is_not_yaml_holds_no_rule_and_nothing_of_it_is_asked() {
    let broken = format!("{RULE}   stray: line\n");
    for mode in ["report", "enforce"] {
        let far = Far::changed(&broken, HEAD)
            .later(|fake| fake.with_var("ORDY_SEMANTIC", mode))
            .scanning("The head.", planted(0.86));

        let run = ran("semantic", &far);

        assert_eq!(run.out.len(), 1, "{mode}: {:?}", run.out);
        assert!(
            run.out[0].starts_with(&format!(
                "[semantic] {}:8: The file is not YAML that reads as a list of rules, so it holds none: ",
                RULES.trim_start_matches("/r/")
            )),
            "{mode}: {}",
            run.out[0]
        );
        assert_eq!(run.exit, Exit::Findings, "{mode}");
        assert_eq!(far.scans(), 0, "{mode}");
    }
}

/// Settings whose text in quotes goes on less deep than its key, or after a
/// tab, are no YAML and state no rule.
///
/// Scenario: beside the stand-in rule file, the root `perch.yaml` holds a
/// list of one rule under `rules`, whose sentence stands in double quotes
/// over two lines. The members are the settings whose second line opens
/// one space in, less deep than the rule's keys, and with a tab; beside
/// them stand the settings whose second line opens four spaces in. The run
/// reports, and the change's one test is quiet.
///
/// Expected behavior:
/// - each member prints nothing and exits 0, as settings that do not read
///   as YAML;
/// - the settings whose second line opens four spaces in print one finding
///   of `semantic`, at line 1 of `perch.yaml`, which says that the file
///   states rules, and exit 1;
/// - the stand-in rule is asked each time: one scan is started.
#[test]
fn settings_whose_quoted_text_goes_on_less_deep_than_its_key_or_after_a_tab_state_no_rule() {
    let settings = |second: &str| {
        format!(
            "scan_types: [lint]\nrules:\n- name: STRAY-RULE\n  min: 70\n  gate: true\n  ensure: \"It holds\n{second}here.\"\n"
        )
    };
    for second in [" ", "\t"] {
        let far = beside(|fake| fake.with_file("/r/perch.yaml", &settings(second)));

        let run = ran("semantic", &far);

        assert_eq!((run.out.len(), run.exit), (0, Exit::Clean), "{second:?}");
        assert_eq!(far.scans(), 1, "{second:?}");
    }
    let far = beside(|fake| fake.with_file("/r/perch.yaml", &settings("    ")));

    let run = ran("semantic", &far);

    assert_eq!(
        run.out,
        [format!(
            "[semantic] perch.yaml:1: The file states rules, {MOVE}"
        )]
    );
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(far.scans(), 1);
}
