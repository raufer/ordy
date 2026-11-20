// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{Each, Rule, parse};

/// The file that the stand-in rules are read from.
const PATH: &str = ".perch/rules/tests.yaml";

/// A rule file with two rules: one with every key and its sentence as a
/// block, on line 2, and one with the keys it must state and its sentence
/// on the key's own line, on line 15.
const TWO: &str = "# The rules of tests.\n- name: TEST-005.outcomes\n  where: \"**/*.rs\"\n  except: 'upstream/**'\n  each: test\n  sees: file\n  context: AGENTS.md\n  min: 70\n  gate: false\n  ensure: >-\n    Every outcome that the list names\n    is asserted. A second sentence.\n\n# The second.\n- name: LAYER-API\n  min: 80\n  gate: true\n  ensure: A face adapts and never decides.\n";

/// The findings of `text`, each as its line and its message.
fn faults(text: &str) -> Vec<(u32, String)> {
    let (_, faults) = parse(PATH, text);
    faults
        .into_iter()
        .map(|fault| {
            assert_eq!(
                (fault.lint.as_str(), fault.path.as_str()),
                ("semantic", PATH)
            );
            (fault.line, fault.message)
        })
        .collect()
}

/// A rule with only the keys it must state, and then `keys`.
fn with(keys: &str) -> String {
    format!("- name: R-1\n  min: 70\n  gate: false\n  ensure: It holds.\n{keys}")
}

/// A rule is read with each of its keys, from a block or from one line.
///
/// Scenario: a file holds two rules under comments: the first states every
/// key, its globs in double and in single quotes and its sentence as a
/// block of two lines; the second states `name`, `min`, `gate` and a
/// sentence on the key's own line.
///
/// Expected behavior:
/// - nothing is at fault;
/// - the first rule is `TEST-005.outcomes`, on line 2, of tests, with its
///   two globs without their quotes, its whole file sent, its document, a
///   floor of 70, no gate and the two lines of its sentence;
/// - the second is `LAYER-API`, on line 15, of files, with no glob, no
///   document, a floor of 80, a gate and its one line.
#[test]
fn a_rule_is_read_with_each_of_its_keys() {
    let (rules, faults) = parse(PATH, TWO);

    assert_eq!(faults, []);
    assert_eq!(
        rules,
        [
            Rule {
                id: "TEST-005.outcomes".to_owned(),
                file: PATH.to_owned(),
                line: 2,
                covers: Some("**/*.rs".to_owned()),
                spares: Some("upstream/**".to_owned()),
                each: Each::Test,
                sees_file: true,
                context: Some("AGENTS.md".to_owned()),
                floor: 70,
                gates: false,
                ensure: vec![
                    "Every outcome that the list names".to_owned(),
                    "is asserted. A second sentence.".to_owned(),
                ],
            },
            Rule {
                id: "LAYER-API".to_owned(),
                file: PATH.to_owned(),
                line: 15,
                covers: None,
                spares: None,
                each: Each::File,
                sees_file: false,
                context: None,
                floor: 80,
                gates: true,
                ensure: vec!["A face adapts and never decides.".to_owned()],
            },
        ]
    );
}

/// A key that the tool does not read is a finding, and its rule is put to
/// nothing.
///
/// Scenario: a rule states `disabled: true`, a key of perch's own that the
/// tool does not read, on line 5, after the four keys it must state.
///
/// Expected behavior:
/// - no rule is read;
/// - one finding, on line 5, says that the rule `R-1` has a key `disabled`,
///   which the tool does not read.
#[test]
fn a_key_that_the_tool_does_not_read_is_a_finding() {
    let text = with("  disabled: true\n");

    assert_eq!(parse(PATH, &text).0, []);
    assert_eq!(
        faults(&text),
        [(
            5,
            "The rule `R-1` has a key `disabled`, which the tool does not read.".to_owned()
        )]
    );
}

/// Each value out of its range is a finding at its key's line.
///
/// Scenario: the members are one rule for each value that the reader
/// refuses: a `where` in a form the tool does not match, an `except` with a
/// set of characters, an `each` that is no unit, a `sees` that reaches past
/// the file, a `context` that leaves the tree, a floor under 50, a floor of
/// 100, a floor that is no number, and a gate that is neither word. Each
/// rule states its other keys first, and the member's key last.
///
/// Expected behavior:
/// - each member gives no rule;
/// - each gives one finding, on its key's line, the last;
/// - the finding opens by naming the rule, the key and the value as stated.
#[test]
fn each_value_out_of_its_range_is_a_finding_at_its_key_s_line() {
    let members = [
        ("where", "callers of issues"),
        ("except", "src/[ab].rs"),
        ("each", "class"),
        ("sees", "calls"),
        ("context", "../AGENTS.md"),
        ("min", "49"),
        ("min", "100"),
        ("min", "high"),
        ("gate", "yes"),
    ];
    for (key, value) in members {
        let base = with("");
        let kept: Vec<&str> = base
            .lines()
            .filter(|line| !line.trim_start().starts_with(&format!("{key}:")))
            .collect();
        let text = format!("{}\n  {key}: {value}\n", kept.join("\n"));
        let line = u32::try_from(kept.len() + 1).unwrap();

        let found = faults(&text);

        assert_eq!(parse(PATH, &text).0, [], "{key}: {value}");
        assert_eq!(found.len(), 1, "{key}: {value}: {found:?}");
        assert_eq!(found[0].0, line, "{key}: {value}");
        assert!(
            found[0].1.starts_with(&format!(
                "The rule `R-1` states `{key}` as `{value}`, which is not "
            )),
            "{key}: {value}: {}",
            found[0].1
        );
    }
}

/// A rule named for the command's own id is a finding.
///
/// Scenario: a rule states `name: semantic`, the id that the command's own
/// findings carry, with the three other keys it must state.
///
/// Expected behavior:
/// - no rule is read;
/// - one finding, on line 1, says that the rule states `name` as
///   `semantic`, and what a name may be.
#[test]
fn a_rule_named_for_the_command_s_own_id_is_a_finding() {
    let text = "- name: semantic\n  min: 70\n  gate: false\n  ensure: It holds.\n";

    assert_eq!(parse(PATH, text).0, []);
    assert_eq!(
        faults(text),
        [(
            1,
            "The rule `semantic` states `name` as `semantic`, which is not an id of letters, digits, `-`, `.` and `_`, and other than `semantic`, the id of the command's own findings.".to_owned()
        )]
    );
}

/// The floor's range is read at both its ends.
///
/// Scenario: two rules state a floor of 50 and of 99, the least and the
/// most that the reader takes.
///
/// Expected behavior:
/// - neither is at fault;
/// - each is read, with its floor.
#[test]
fn the_floor_s_range_is_read_at_both_its_ends() {
    for floor in [50, 99] {
        let text = format!("- name: R-1\n  min: {floor}\n  gate: false\n  ensure: It holds.\n");

        let (rules, faults) = parse(PATH, &text);

        assert_eq!(faults, [], "{floor}");
        assert_eq!(
            rules.iter().map(|rule| rule.floor).collect::<Vec<_>>(),
            [floor]
        );
    }
}

/// A rule that states no `name`, `min`, `gate` or `ensure` is a finding.
///
/// Scenario: the members are the four keys that a rule must state; each is
/// taken out of a rule that states the four, and for `name` the item opens
/// with `min` in its place.
///
/// Expected behavior:
/// - each member gives no rule;
/// - each gives one finding on line 1, the item's, that says the rule
///   states no such key: the rule is named `R-1`, or `<no name>` where its
///   name is what is missing.
#[test]
fn a_rule_that_states_no_name_min_gate_or_ensure_is_a_finding() {
    let members = [
        (
            "name",
            "- min: 70\n  gate: false\n  ensure: It holds.\n",
            "<no name>",
        ),
        (
            "min",
            "- name: R-1\n  gate: false\n  ensure: It holds.\n",
            "R-1",
        ),
        (
            "gate",
            "- name: R-1\n  min: 70\n  ensure: It holds.\n",
            "R-1",
        ),
        ("ensure", "- name: R-1\n  min: 70\n  gate: false\n", "R-1"),
    ];
    for (key, text, named) in members {
        assert_eq!(parse(PATH, text).0, [], "{key}");
        assert_eq!(
            faults(text),
            [(1, format!("The rule `{named}` states no `{key}`."))],
            "{key}"
        );
    }
}

/// A key stated twice, a value given as a block, and a line of no form are
/// each a finding.
///
/// Scenario: three files: one states `min` a second time on line 5; one
/// gives `where` as a block on line 5, its text on line 6; one holds a line
/// that is no key, three spaces in, on line 5.
///
/// Expected behavior:
/// - the first gives no rule and one finding on line 5, that `min` is
///   stated a second time;
/// - the second gives no rule and one finding on line 5, that `where` is
///   stated as a block;
/// - the third gives one finding on line 5, that the line is in no form
///   that the tool reads of a rule file.
#[test]
fn a_second_key_a_block_and_a_line_of_no_form_are_each_a_finding() {
    let twice = with("  min: 80\n");
    assert_eq!(parse(PATH, &twice).0, []);
    assert_eq!(
        faults(&twice),
        [(5, "The rule `R-1` states `min` a second time.".to_owned())]
    );

    let block = with("  where: >-\n    src/**\n");
    assert_eq!(parse(PATH, &block).0, []);
    assert_eq!(
        faults(&block),
        [(5, "The rule `R-1` states `where` as a block.".to_owned())]
    );

    assert_eq!(
        faults(&with("   each test\n")),
        [(
            5,
            "The line is in no form that the tool reads of a rule file.".to_owned()
        )]
    );
}

/// A rule covers a path inside its `where` and outside its `except`.
///
/// Scenario: the first stand-in rule, of `**/*.rs` except `upstream/**`,
/// and the second, which states no glob, are asked of four paths.
///
/// Expected behavior:
/// - the first covers a Rust file of the tool;
/// - it does not cover a Python file, nor a Rust file under `upstream/`;
/// - the second covers a hub, which no glob of the first reaches.
#[test]
fn a_rule_covers_a_path_inside_its_where_and_outside_its_except() {
    let (rules, _) = parse(PATH, TWO);

    assert!(rules[0].covers("tools/xtask/src/finding.rs"));
    assert!(!rules[0].covers("python/tests/test_version.py"));
    assert!(!rules[0].covers("upstream/grimp/src/lib.rs"));
    assert!(rules[1].covers("tools/AGENTS.md"));
}

/// perch is shown a rule for one file alone, with no floor and no gate.
///
/// Scenario: the first stand-in rule, with every key, is written for a file
/// whose name holds a double quote, `crates/a/src/it"s.rs`, and the second,
/// with the keys it must state, for `crates/faces/cli/src/lib.rs`.
///
/// Expected behavior:
/// - the first is exactly the text below: its `where` is the file's path in
///   double quotes, the quote in it escaped; it keeps `each`, `sees`, its
///   document and the lines of its sentence; it states no `min` and no
///   `except`, and its gate is `false`;
/// - the second is exactly the text below: of files, with a gate of
///   `false` though the rule gates.
#[test]
fn perch_is_shown_a_rule_for_one_file_alone_with_no_floor_and_no_gate() {
    let (rules, _) = parse(PATH, TWO);

    assert_eq!(
        rules[0].shown("crates/a/src/it\"s.rs"),
        "- name: TEST-005.outcomes\n  where: \"crates/a/src/it\\\"s.rs\"\n  each: test\n  sees: file\n  context: \"AGENTS.md\"\n  gate: false\n  ensure: >-\n    Every outcome that the list names\n    is asserted. A second sentence.\n"
    );
    assert_eq!(
        rules[1].shown("crates/faces/cli/src/lib.rs"),
        "- name: LAYER-API\n  where: \"crates/faces/cli/src/lib.rs\"\n  each: file\n  gate: false\n  ensure: >-\n    A face adapts and never decides.\n"
    );
}

/// A rule's sentence is the first of its `ensure`, on one line.
///
/// Scenario: the first stand-in rule's `ensure` holds two sentences over
/// two lines; the second's is one sentence.
///
/// Expected behavior:
/// - the first gives `Every outcome that the list names is asserted.`;
/// - the second gives `A face adapts and never decides.`.
#[test]
fn a_rule_s_sentence_is_the_first_of_its_ensure_on_one_line() {
    let (rules, _) = parse(PATH, TWO);

    assert_eq!(
        rules[0].sentence(),
        "Every outcome that the list names is asserted."
    );
    assert_eq!(rules[1].sentence(), "A face adapts and never decides.");
}
