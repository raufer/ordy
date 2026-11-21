// SPDX-License-Identifier: MIT OR Apache-2.0
use serde_json::json;

use super::{Each, Rule, open, parse};

mod yaml;

/// The file that the stand-in rules are read from.
const PATH: &str = ".perch/rules/tests.yaml";

/// A rule file with two rules: one with every key and its sentence as a
/// block, on line 2, and one with the keys it must state and its sentence
/// on the key's own line, on line 15.
const TWO: &str = "# The rules of tests.\n- name: TEST-005.outcomes\n  where: \"**/*.rs\"\n  except: 'upstream/**'\n  each: test\n  sees: file\n  context: AGENTS.md\n  min: 70\n  gate: false\n  ensure: >-\n    Every outcome that the list names\n    is asserted. A second sentence.\n\n# The second.\n- name: LAYER-API\n  min: 80\n  gate: true\n  ensure: A face adapts and never decides.\n";

/// Holds that every finding of `text` is `[semantic]`, at the rule file, and
/// returns each as its line and its message.
fn assert_rule_file_faults(text: &str) -> Vec<(u32, String)> {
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

/// The ids of the rules that `text` gives.
fn ids(text: &str) -> Vec<String> {
    let (rules, _) = parse(PATH, text);
    rules.into_iter().map(|rule| rule.id).collect()
}

/// A rule with only the keys it must state, and then `keys`.
fn with(keys: &str) -> String {
    format!("- name: R-1\n  min: 70\n  gate: false\n  ensure: It holds.\n{keys}")
}

/// A rule is read with each of its keys, from a block or from one line.
///
/// Scenario: a file holds two rules under comments: the first states every
/// key, its globs in double and in single quotes and its sentence as a
/// folded block of two lines; the second states `name`, `min`, `gate` and a
/// sentence on the key's own line.
///
/// Expected behavior:
/// - nothing is at fault;
/// - the first rule is `TEST-005.outcomes`, on line 2, of tests, with its
///   two globs without their quotes, its whole file sent, its document, a
///   floor of 70, no gate and its sentence folded to one line; its `where`
///   stands on line 3 and its `context` on line 7;
/// - the second is `LAYER-API`, on line 15, of files, with no glob, no
///   document, a floor of 80, a gate and its one line; each of the two keys
///   that it does not state is placed at the rule's own line.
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
                where_line: 3,
                context_line: 7,
                covers: Some("**/*.rs".to_owned()),
                spares: Some("upstream/**".to_owned()),
                each: Each::Test,
                sees_file: true,
                context: Some("AGENTS.md".to_owned()),
                floor: 70,
                gates: false,
                ensure: "Every outcome that the list names is asserted. A second sentence."
                    .to_owned(),
            },
            Rule {
                id: "LAYER-API".to_owned(),
                file: PATH.to_owned(),
                line: 15,
                where_line: 15,
                context_line: 15,
                covers: None,
                spares: None,
                each: Each::File,
                sees_file: false,
                context: None,
                floor: 80,
                gates: true,
                ensure: "A face adapts and never decides.".to_owned(),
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
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - no rule is read;
/// - one finding, on line 5, says that the rule `R-1` has a key `disabled`,
///   which the tool does not read.
#[test]
fn a_key_that_the_tool_does_not_read_is_a_finding() {
    let text = with("  disabled: true\n");

    assert_eq!(ids(&text), [""; 0]);
    assert_eq!(
        assert_rule_file_faults(&text),
        [(
            5,
            "The rule `R-1` has a key `disabled`, which the tool does not read.".to_owned()
        )]
    );
}

/// A fault in one rule leaves the rules beside it in force.
///
/// Scenario: a file holds three rules: `R-1`, sound; `R-2`, whose floor on
/// line 6 is 49; and `R-3`, sound.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - `R-1` and `R-3` are read, and `R-2` is not;
/// - one finding, on line 6, is about the floor of `R-2`.
#[test]
fn a_fault_in_one_rule_leaves_the_rules_beside_it_in_force() {
    let rule = |id: &str, floor: u32| {
        format!("- name: {id}\n  min: {floor}\n  gate: false\n  ensure: It holds.\n")
    };
    let text = format!("{}{}{}", rule("R-1", 70), rule("R-2", 49), rule("R-3", 70));

    let found = assert_rule_file_faults(&text);

    assert_eq!(ids(&text), ["R-1", "R-3"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, 6);
    assert!(
        found[0]
            .1
            .starts_with("The rule `R-2` states `min` as `49`"),
        "{}",
        found[0].1
    );
}

/// Each value out of its range is a finding at its key's line.
///
/// Scenario: the members are one rule for each value that the reader
/// refuses, with the value as the finding shows it: a `where` in a form of
/// perch's that the tool does not match, an `except` with a set of
/// characters, an `each` that is no unit, a `sees` that reaches past the
/// file, a floor under 50, a floor of 100, a floor that is a word, a floor
/// with a fraction, a floor in quotes, a gate that is YAML 1.1's word for
/// true, a gate in quotes, and a sentence that is a list. Each rule states
/// its other keys first, and the member's key last.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - each member gives no rule;
/// - each gives one finding, on its key's line, the last;
/// - the finding opens by naming the rule, the key and the value: a text
///   where a number or a truth is wanted is shown in its quotes.
#[test]
fn each_value_out_of_its_range_is_a_finding_at_its_key_s_line() {
    let members = [
        ("where", "callers of issues", "callers of issues"),
        ("except", "src/[ab].rs", "src/[ab].rs"),
        ("each", "class", "class"),
        ("sees", "calls", "calls"),
        ("min", "49", "49"),
        ("min", "100", "100"),
        ("min", "high", "\"high\""),
        ("min", "70.5", "70.5"),
        ("min", "\"70\"", "\"70\""),
        ("gate", "yes", "\"yes\""),
        ("gate", "\"false\"", "\"false\""),
        ("ensure", "[a, b]", "[\"a\",\"b\"]"),
    ];
    for (key, value, shown) in members {
        let stated = ["name: R-1", "min: 70", "gate: false", "ensure: It holds."];
        let mut kept: Vec<String> = stated
            .iter()
            .filter(|line| !line.starts_with(&format!("{key}:")))
            .map(|line| (*line).to_owned())
            .collect();
        kept.push(format!("{key}: {value}"));
        let text = format!("- {}\n", kept.join("\n  "));
        let line = u32::try_from(kept.len()).unwrap();

        let found = assert_rule_file_faults(&text);

        assert_eq!(ids(&text), [""; 0], "{key}: {value}");
        assert_eq!(found.len(), 1, "{key}: {value}: {found:?}");
        assert_eq!(found[0].0, line, "{key}: {value}");
        assert!(
            found[0].1.starts_with(&format!(
                "The rule `R-1` states `{key}` as `{shown}`, which is not "
            )),
            "{key}: {value}: {}",
            found[0].1
        );
    }
}

/// A document is never a file that git or perch reads as its own.
///
/// Scenario: the members are paths that a rule may name as its `context`,
/// and paths that it may not: under `.git/` at the root and deeper, under
/// `.perch/`, named `perch.yaml` or `.gitattributes` at the root and
/// deeper, each also in another spelling of capitals; leaving the tree,
/// with `/` and with `\`; from the machine's root and from a drive; with
/// an empty part; and empty. One rule names `.git/config`.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - `AGENTS.md`, `tools/xtask/AGENTS.md` and `docs/.perch/notes.md` may be
///   sent;
/// - none of the others may;
/// - the rule that names `.git/config` gives no rule and one finding on its
///   key's line, which says what a `context` is.
#[test]
fn a_document_is_never_a_file_that_git_or_perch_reads_as_its_own() {
    for path in ["AGENTS.md", "tools/xtask/AGENTS.md", "docs/.perch/notes.md"] {
        assert!(open(path), "{path}");
    }
    for path in [
        ".git/config",
        "crates/a/.git/config",
        "crates/a/.GIT/config",
        ".perch/closures.json",
        ".Perch/closures.json",
        "perch.yaml",
        "docs/perch.yaml",
        "Perch.YAML",
        ".gitattributes",
        "docs/.gitattributes",
        "docs/.GITATTRIBUTES",
        "../AGENTS.md",
        "docs/../../AGENTS.md",
        "..\\AGENTS.md",
        "/etc/hosts",
        "C:/notes.md",
        "docs//notes.md",
        "",
    ] {
        assert!(!open(path), "{path}");
    }
    let text = with("  context: .git/config\n");
    assert_eq!(ids(&text), [""; 0]);
    assert_eq!(
        assert_rule_file_faults(&text),
        [(
            5,
            "The rule `R-1` states `context` as `.git/config`, which is not a path or a file's name, in the tree, outside `.git/` and `.perch/`, and no `perch.yaml` or `.gitattributes`.".to_owned()
        )]
    );
}

/// A rule named for the command's own id is a finding.
///
/// Scenario: a rule states `name: semantic`, the id that the command's own
/// findings carry, with the three other keys it must state.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - no rule is read;
/// - one finding, on line 1, says that the rule states `name` as
///   `semantic`, and what a name may be.
#[test]
fn a_rule_named_for_the_command_s_own_id_is_a_finding() {
    let text = "- name: semantic\n  min: 70\n  gate: false\n  ensure: It holds.\n";

    assert_eq!(ids(text), [""; 0]);
    assert_eq!(
        assert_rule_file_faults(text),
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
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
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
        assert_eq!(ids(text), [""; 0], "{key}");
        assert_eq!(
            assert_rule_file_faults(text),
            [(1, format!("The rule `{named}` states no `{key}`."))],
            "{key}"
        );
    }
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

/// A rule of methods or of tests covers Rust and Python files alone.
///
/// Scenario: three rules with no glob, one of files, one of methods and
/// one of tests, are asked of a Rust file, a Python file, a document, a
/// manifest and a file with no extension.
///
/// Expected behavior:
/// - the rule of files covers the five;
/// - the rule of methods covers the Rust file and the Python file, and
///   none of the other three;
/// - the rule of tests covers the same two alone.
#[test]
fn a_rule_of_methods_or_of_tests_covers_rust_and_python_files_alone() {
    let paths = [
        "crates/a/src/lib.rs",
        "python/tests/test_version.py",
        "docs/guide.md",
        "Cargo.toml",
        "Makefile",
    ];
    let covered = |each: &str| -> Vec<bool> {
        let (rules, faults) = parse(PATH, &with(&format!("  each: {each}\n")));
        assert_eq!(faults, [], "{each}");
        paths.iter().map(|path| rules[0].covers(path)).collect()
    };

    assert_eq!(covered("file"), [true, true, true, true, true]);
    assert_eq!(covered("method"), [true, true, false, false, false]);
    assert_eq!(covered("test"), [true, true, false, false, false]);
}

/// perch is shown a rule for one file alone, with no floor and no gate.
///
/// Scenario: the first stand-in rule, with every key, is shown for a file
/// whose name holds a double quote, `crates/a/src/it"s.rs`, and the second,
/// with the keys it must state, for `crates/faces/cli/src/lib.rs`.
///
/// Expected behavior:
/// - the first is a map of seven keys: its `where` is the file's path; it
///   keeps `each`, `sees`, its document and its sentence; it states no
///   `min` and no `except`, and its gate is `false`;
/// - the second is a map of five keys: of files, with a gate of `false`
///   though the rule gates;
/// - written out, the first is one line of JSON, the quote in the path
///   escaped by the writer.
#[test]
fn perch_is_shown_a_rule_for_one_file_alone_with_no_floor_and_no_gate() {
    let (rules, _) = parse(PATH, TWO);

    let first = rules[0].shown("crates/a/src/it\"s.rs");

    assert_eq!(
        first,
        json!({
            "context": "AGENTS.md",
            "each": "test",
            "ensure": "Every outcome that the list names is asserted. A second sentence.",
            "gate": false,
            "name": "TEST-005.outcomes",
            "sees": "file",
            "where": "crates/a/src/it\"s.rs",
        })
    );
    assert_eq!(
        rules[1].shown("crates/faces/cli/src/lib.rs"),
        json!({
            "each": "file",
            "ensure": "A face adapts and never decides.",
            "gate": false,
            "name": "LAYER-API",
            "where": "crates/faces/cli/src/lib.rs",
        })
    );
    assert_eq!(
        first.to_string(),
        "{\"context\":\"AGENTS.md\",\"each\":\"test\",\"ensure\":\"Every outcome that the list names is asserted. A second sentence.\",\"gate\":false,\"name\":\"TEST-005.outcomes\",\"sees\":\"file\",\"where\":\"crates/a/src/it\\\"s.rs\"}"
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
