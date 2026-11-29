// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rule files as YAML: a value is what a parser of YAML reads, and a
//! file that is not YAML holds no rule.

use super::{PATH, assert_rule_file_faults, ids, with};
use crate::semantic::rules::{names, parse};

/// A rule file whose one rule, `R-1`, states its sentence in double quotes
/// over lines 4 and 5, line 5 opening with `second`.
fn continued(second: &str) -> String {
    format!("- name: R-1\n  min: 70\n  gate: false\n  ensure: \"It holds\n{second}here.\"\n")
}

/// A value is what YAML says it is, whatever stands after it.
///
/// Scenario: one rule states each key with a comment after its value: its
/// `where` in double quotes, its `except` in single quotes, its floor and
/// its gate bare, and its sentence bare on the key's own line. A second
/// rule states its sentence as a literal block that keeps its last line
/// breaks, with `#` inside the text, and a file opens with `---`.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - nothing is at fault in either file;
/// - the first rule's `where` is `src/**/*.rs`, its `except`
///   `src/gen/**`, its floor 70, its gate set, and its sentence
///   `It holds.`: no comment is part of a value;
/// - the second rule's sentence is its text, with the `#` that is inside
///   it and without the line breaks around it;
/// - the file that opens with `---` gives its rule.
#[test]
fn a_value_is_what_yaml_says_it_is_whatever_stands_after_it() {
    let commented = "- name: R-1   # the id\n  where: \"src/**/*.rs\"   # the sources\n  except: 'src/gen/**' # generated\n  min: 70 # the floor\n  gate: true # it gates\n  ensure: It holds.   # never sent\n";
    let block = "- name: R-2\n  min: 70\n  gate: false\n  ensure: |+\n    Each test names # its outcome.\n\n";

    let (rules, found) = parse(PATH, commented);

    assert_eq!(found, []);
    let read: Vec<_> = rules
        .iter()
        .map(|rule| {
            (
                rule.id.as_str(),
                rule.covers.as_deref(),
                rule.spares.as_deref(),
                rule.floor,
                rule.gates,
                rule.ensure.as_str(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [(
            "R-1",
            Some("src/**/*.rs"),
            Some("src/gen/**"),
            70,
            true,
            "It holds."
        )]
    );
    let (rules, found) = parse(PATH, block);
    assert_eq!(found, []);
    let sentences: Vec<&str> = rules.iter().map(|rule| rule.ensure.as_str()).collect();
    assert_eq!(sentences, ["Each test names # its outcome."]);
    assert_eq!(assert_rule_file_faults(&format!("---\n{}", with(""))), []);
    assert_eq!(ids(&format!("---\n{}", with(""))), ["R-1"]);
}

/// A rule file is flat: an alias and a merge key are refused at their line.
///
/// Scenario: the members are three files. In the first, `R-1` gives its
/// `where` an anchor on line 2, and `R-2` takes its `where` from it on line
/// 7. In the second, the whole of `R-1` is given an anchor, and a second
/// item on line 6 is an alias of it. In the third, `R-2` merges a map with
/// `<<` on line 5.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - in the first, `R-1` is read with the value that its anchor names, and
///   `R-2` is not: one finding on line 7 says that it takes `where` from an
///   anchor;
/// - in the second, `R-1` is read once, and one finding on line 6 says that
///   the rule is taken from an anchor;
/// - in the third, `R-1` is read and `R-2` is not: one finding on line 5
///   says that it merges another map, and one that it states no `min`,
///   since the merged floor is not taken.
#[test]
fn a_rule_file_is_flat_an_alias_and_a_merge_key_are_refused_at_their_line() {
    let alias = "- name: R-1\n  where: &src \"src/**/*.rs\"\n  min: 70\n  gate: false\n  ensure: It holds.\n- name: R-2\n  where: *src\n  min: 70\n  gate: false\n  ensure: It holds.\n";
    let whole = "- &first\n  name: R-1\n  min: 70\n  gate: false\n  ensure: It holds.\n- *first\n";
    let merge = format!(
        "{}- <<: {{min: 80}}\n  name: R-2\n  gate: false\n  ensure: It holds.\n",
        with("")
    );

    let (rules, _) = parse(PATH, alias);
    let covers: Vec<_> = rules
        .iter()
        .map(|rule| (rule.id.as_str(), rule.covers.as_deref()))
        .collect();
    assert_eq!(covers, [("R-1", Some("src/**/*.rs"))]);
    assert_eq!(
        assert_rule_file_faults(alias),
        [(
            7,
            "The rule `R-2` takes `where` from an anchor, and a rule file is flat.".to_owned()
        )]
    );
    assert_eq!(ids(whole), ["R-1"]);
    assert_eq!(
        assert_rule_file_faults(whole),
        [(
            6,
            "The rule `R-1` is taken from an anchor, and a rule file is flat.".to_owned()
        )]
    );
    assert_eq!(ids(&merge), ["R-1"]);
    assert_eq!(
        assert_rule_file_faults(&merge),
        [
            (
                5,
                "The rule `R-2` merges another map with `<<`, and a rule file is flat.".to_owned()
            ),
            (5, "The rule `R-2` states no `min`.".to_owned()),
        ]
    );
}

/// A file that is not YAML, or is no list of rules, holds no rule.
///
/// Scenario: the members are files with a sound rule, `R-1`, and one thing
/// wrong, each with the line of the fault: a line three spaces in, after a
/// block; `min` stated a second time; a key four spaces in, under a key
/// that has its value; the rules under a key `rules`; a second document,
/// found at its first item; an item that is a text; and a text in quotes
/// that never closes, found on the line after the file's last, where the
/// text runs out; and a list in brackets whose closing bracket stands at
/// the depth of its key.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - each member gives no rule at all, the sound one neither;
/// - each gives one finding, at the line of the fault;
/// - the finding says in the tool's words that the file is not YAML that
///   reads as a list of rules, so it holds none, and then the parser's
///   reason, whatever its words: one line that is not empty, names no
///   place, ends where the parser's advice to a caller would begin, at
///   `, set ` or at `; use `, and closes with a full stop.
#[test]
fn a_file_that_is_not_yaml_or_is_no_list_of_rules_holds_no_rule() {
    let sound = with("");
    let members = [
        (
            "- name: R-0\n  min: 70\n  gate: false\n  ensure: >-\n    It holds.\n   stray: line\n"
                .to_owned(),
            6,
            "a line three spaces in",
        ),
        (with("  min: 80\n"), 5, "`min` a second time"),
        (with("    each: test\n"), 5, "a key four spaces in"),
        (format!("rules:\n{sound}"), 1, "the rules under a key"),
        (format!("{sound}---\n{sound}"), 6, "a second document"),
        (
            format!("{sound}- just a text\n"),
            5,
            "an item that is a text",
        ),
        (
            "- name: R-1\n  ensure: \"never closed\n".to_owned(),
            3,
            "a text in quotes that never closes",
        ),
        (
            format!("{sound}  except: [\n    a\n  ]\n"),
            7,
            "a list in brackets closed at its key's depth",
        ),
    ];
    for (text, line, member) in members {
        let found = assert_rule_file_faults(&text);
        let reason = found.first().and_then(|(_, said)| {
            said.strip_prefix(
                "The file is not YAML that reads as a list of rules, so it holds none: ",
            )?
            .strip_suffix('.')
        });

        assert_eq!(ids(&text), [""; 0], "{member}");
        assert_eq!(
            found.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
            [line],
            "{member}: {found:?}"
        );
        assert!(
            reason.is_some_and(|reason| {
                !reason.is_empty()
                    && !reason.contains('\n')
                    && !reason.contains(" at line ")
                    && !reason.contains(", set ")
                    && !reason.contains("; use ")
            }),
            "{member}: {found:?}"
        );
    }
}

/// A deeper line continues the value above it, as YAML says, and is never
/// read as a key.
///
/// Scenario: a rule states its name on line 1, and line 2, one space
/// deeper than the rule's keys, reads `each test`.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - no rule is read: the name is `R-1 each test`, which is no id;
/// - the one finding is on line 1, the name's, and none says that the rule
///   is asked of tests.
#[test]
fn a_deeper_line_continues_the_value_above_it_and_is_never_read_as_a_key() {
    let text = "- name: R-1\n   each test\n  min: 70\n  gate: false\n  ensure: It holds.\n";

    let found = assert_rule_file_faults(text);

    assert_eq!(ids(text), [""; 0]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, 1);
    assert!(
        found[0].1.starts_with(
            "The rule `R-1 each test` states `name` as `R-1 each test`, which is not an id"
        ),
        "{}",
        found[0].1
    );
}

/// An empty file, and a file of comments alone, hold no rule and no fault.
///
/// Scenario: the members are an empty text, a text of one comment, and a
/// text that is an empty list.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - each gives no rule;
/// - none is at fault.
#[test]
fn an_empty_file_and_a_file_of_comments_alone_hold_no_rule_and_no_fault() {
    for text in ["", "# The rules of tests, none yet.\n", "[]\n"] {
        assert_eq!(ids(text), [""; 0], "{text:?}");
        assert_eq!(assert_rule_file_faults(text), [], "{text:?}");
    }
}

/// A text in quotes that goes on less deep than its key, or after a tab,
/// makes the file no YAML.
///
/// Scenario: a rule states its sentence in double quotes over lines 4 and
/// 5. The members are the file whose line 5 opens one space in, less deep
/// than the rule's keys, and the file whose line 5 opens with a tab;
/// beside them stands the file whose line 5 opens four spaces in.
///
/// Expected behavior:
/// - every finding is `[semantic]`, at the rule file `.perch/rules/tests.yaml`;
/// - each member gives no rule and one finding, at line 5, which opens
///   with the tool's sentence that the file is not YAML that reads as a
///   list of rules, so it holds none;
/// - the file whose line 5 opens four spaces in gives the rule `R-1` and
///   no finding.
#[test]
fn a_quoted_text_that_goes_on_less_deep_than_its_key_or_after_a_tab_makes_the_file_no_yaml() {
    let sound = continued("    ");
    for second in [" ", "\t"] {
        let text = continued(second);
        let found = assert_rule_file_faults(&text);

        assert_eq!(ids(&text), [""; 0], "{second:?}");
        assert_eq!(
            found.iter().map(|(at, _)| *at).collect::<Vec<_>>(),
            [5],
            "{second:?}: {found:?}"
        );
        assert!(
            found.iter().all(|(_, said)| said.starts_with(
                "The file is not YAML that reads as a list of rules, so it holds none: "
            )),
            "{second:?}: {found:?}"
        );
    }
    assert_eq!(ids(&sound), ["R-1"]);
    assert_eq!(assert_rule_file_faults(&sound), []);
}

/// A file whose text in quotes goes on less deep than its key, or after a
/// tab, names no rule.
///
/// Scenario: a rule file's one item states the name `R-1`, and its
/// sentence in double quotes over lines 4 and 5. Three such files are
/// asked for the names that their items state: line 5 opens one space in,
/// less deep than the item's keys; with a tab; and four spaces in.
///
/// Expected behavior:
/// - the first two name nothing, as a file that is no list of maps;
/// - the third names `R-1`.
#[test]
fn a_file_whose_quoted_text_goes_on_less_deep_than_its_key_or_after_a_tab_names_no_rule() {
    assert_eq!(names(&continued(" ")), [""; 0]);
    assert_eq!(names(&continued("\t")), [""; 0]);
    assert_eq!(names(&continued("    ")), ["R-1"]);
}
