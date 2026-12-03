// SPDX-License-Identifier: MIT OR Apache-2.0
//! A record as read: every field, the fields a reader does not know, the version, the values of each set, and what a record holds together.

use serde_json::{Value, json};

use super::example::{EXAMPLE, example, planted};
use crate::{Record, RecordError, Verdict};

/// What the reader expects of a text.
const TEXT: &str = "a text that is not empty";

/// What the reader expects of a mode.
const MODES: &str = "`report` or `hold`";

/// What the reader expects of a rule's verdict.
const VERDICTS: &str = "`kept`, `possibly_broken`, `broken` or `not_judged`";

/// What the reader expects of a finding's verdict.
const FOUND: &str = "`broken` or `possibly_broken`";

/// What the reader expects of a state.
const STATES: &str = "`new`, `owed`, `accepted` or `design`";

/// What the reader expects of an edge.
const EDGES: &str = "`certain` or `possible`";

/// What the reader expects of a line.
const LINE: &str = "a whole number from 1";

/// What the reader expects of a fingerprint.
const TEXTS: &str = "a list of texts";

/// Returns the refusal of the field at `field`, where the reader expected `expected`.
const fn field(field: &'static str, expected: &'static str) -> RecordError {
    RecordError::Field { field, expected }
}

/// Returns the refusal of statement `statement` of section 6 at `name`.
fn unheld(statement: &'static str, name: &str) -> RecordError {
    RecordError::Unheld {
        statement,
        name: name.to_owned(),
    }
}

/// A record with every field is read as the page states each.
///
/// Scenario: the example record of the page, which holds every field of a record, of a rule's record, of a finding's, of a span and of a hop, is read.
///
/// Expected behavior:
/// - the record is exactly the one that the example states: its producer, commit and base, its two rules with their modes and verdicts, and its one finding with every field.
#[test]
fn a_record_with_every_field_is_read_as_the_page_states_each() {
    let read = Record::read(EXAMPLE);

    assert_eq!(read, Ok(example()));
}

/// A record whose optional fields are absent is read, each of them as absent.
///
/// Scenario: the example record is read with no `base`, its finding with no `why`, no `fix` and an empty `chain`, and its state `new` as before.
///
/// Expected behavior:
/// - the record is the example's with no base, and its finding has no why, no fix and no hop.
#[test]
fn a_record_whose_optional_fields_are_absent_is_read_with_each_absent() {
    let line = planted(|value| {
        value.as_object_mut().unwrap().remove("base");
        let finding = value["findings"][0].as_object_mut().unwrap();
        finding.remove("why");
        finding.remove("fix");
        finding.insert("chain".to_owned(), json!([]));
    });
    let mut expected = example();
    expected.base = None;
    expected.findings[0].why = None;
    expected.findings[0].fix = None;
    expected.findings[0].chain = Vec::new();

    let read = Record::read(&line);

    assert_eq!(read, Ok(expected));
}

/// A reader ignores a field that it does not know, in every object of a record.
///
/// Scenario: the example record gains a field `planted` in the record itself, in a rule's record, in its finding, in the finding's span and in its hop.
///
/// Expected behavior:
/// - the record read is exactly the example's.
#[test]
fn a_reader_ignores_a_field_that_it_does_not_know_in_every_object() {
    let line = planted(|value| {
        for pointer in [
            "",
            "/rules/0",
            "/findings/0",
            "/findings/0/span",
            "/findings/0/chain/0",
        ] {
            let object = value.pointer_mut(pointer).unwrap().as_object_mut().unwrap();
            object.insert("planted".to_owned(), json!({ "any": [1] }));
        }
    });

    let read = Record::read(&line);

    assert_eq!(read, Ok(example()));
}

/// A reader refuses a version that it does not know before any other field, and reads version 0 in its plain spelling alone.
///
/// Scenario: the example record is read with `format_version` given as `1`, the text `"0"`, `-1`, `0.5`, `null` and `4294967296`, which is 0 once it is cut to 32 bits, and with none; then with `1` and no `producer`; then as it is, its version `0`; then with the version written into the line in each other spelling of the number 0: a fraction, `0.0`; an exponent in either case, `0e0` and `0E0`; a sign, `-0`; and `1e-400` and `-1e-330`, which the parser rounds to 0.
///
/// Expected behavior:
/// - each of the seven is refused as an unknown version, holding what the record gave: `1`, `"0"`, `-1`, `0.5`, `null`, `4294967296` and `nothing`;
/// - the record of version `1` with no producer is refused for its version, and not for the field;
/// - the record that writes `0` is read as the example;
/// - each of the six spellings that is not plain is refused as an unknown version, holding the number as the parser reads it: `0.0`, `0.0`, `0.0`, `-0.0`, `0.0` and `-0.0`.
#[test]
fn a_reader_refuses_a_version_that_it_does_not_know_before_any_other_field() {
    let given = |version: Option<Value>| {
        planted(|value| {
            let object = value.as_object_mut().unwrap();
            match version {
                Some(version) => object.insert("format_version".to_owned(), version),
                None => object.remove("format_version"),
            };
        })
    };
    let versions = [
        (Some(json!(1)), "1"),
        (Some(json!("0")), "\"0\""),
        (Some(json!(-1)), "-1"),
        (Some(json!(0.5)), "0.5"),
        (Some(Value::Null), "null"),
        (Some(json!(4_294_967_296_u64)), "4294967296"),
        (None, "nothing"),
    ];
    let unknown_and_bare = planted(|value| {
        let object = value.as_object_mut().unwrap();
        object.insert("format_version".to_owned(), json!(1));
        object.remove("producer");
    });
    let spelt = |spelling: &str| {
        EXAMPLE.replacen(
            "\"format_version\":0",
            &format!("\"format_version\":{spelling}"),
            1,
        )
    };
    let spellings = [
        ("0.0", "0.0"),
        ("0e0", "0.0"),
        ("0E0", "0.0"),
        ("-0", "-0.0"),
        ("1e-400", "0.0"),
        ("-1e-330", "-0.0"),
    ];

    for (version, shown) in versions {
        let read = Record::read(&given(version));
        assert_eq!(
            read,
            Err(RecordError::UnknownVersion(shown.to_owned())),
            "{shown}"
        );
    }
    assert_eq!(
        Record::read(&unknown_and_bare),
        Err(RecordError::UnknownVersion("1".to_owned()))
    );
    assert_eq!(Record::read(EXAMPLE), Ok(example()));
    for (spelling, shown) in spellings {
        let read = Record::read(&spelt(spelling));
        assert_eq!(
            read,
            Err(RecordError::UnknownVersion(shown.to_owned())),
            "{spelling}"
        );
    }
}

/// A record that nests 64 levels is read, and one that nests 65 is refused for its depth before its version is read.
///
/// Scenario: the example record gains a field that it does not know, a list nested 63 levels deep, so that the line nests 64 levels with its own object; then one nested a level deeper; then the deeper one with `format_version` 1.
///
/// Expected behavior:
/// - the record of 64 levels is read as the example;
/// - the record of 65 levels is refused for its depth, and so is the one of 65 levels whose version is 1.
#[test]
fn a_record_of_64_levels_is_read_and_one_of_65_is_refused_for_its_depth() {
    let nested = |levels: usize, version: u32| {
        let deep = format!("{}{}", "[".repeat(levels), "]".repeat(levels));
        EXAMPLE.replacen(
            "{\"format_version\":0",
            &format!("{{\"format_version\":{version},\"planted\":{deep}"),
            1,
        )
    };

    let (at, past, past_and_later) = (
        Record::read(&nested(63, 0)),
        Record::read(&nested(64, 0)),
        Record::read(&nested(64, 1)),
    );

    assert_eq!(at, Ok(example()));
    assert_eq!(past, Err(RecordError::TooDeep));
    assert_eq!(past_and_later, Err(RecordError::TooDeep));
}

/// A field that is always present and is missing is refused by its path in the record.
///
/// Scenario: the members are each field that the page's tables give as always present, at every level, each removed in turn from the example record by its place.
///
/// Expected behavior:
/// - each of the 23 records is refused for the missing field, named by its path, with what the reader expected there.
#[test]
fn a_field_that_is_always_present_and_missing_is_refused_by_its_path() {
    let fields = [
        ("", "producer", field("producer", TEXT)),
        ("", "commit", field("commit", TEXT)),
        ("", "rules", field("rules", "a list")),
        ("", "findings", field("findings", "a list")),
        ("/rules/0", "id", field("rules.id", TEXT)),
        ("/rules/0", "mode", field("rules.mode", MODES)),
        ("/rules/0", "verdict", field("rules.verdict", VERDICTS)),
        ("/findings/0", "code", field("findings.code", TEXT)),
        ("/findings/0", "mode", field("findings.mode", MODES)),
        ("/findings/0", "verdict", field("findings.verdict", FOUND)),
        ("/findings/0", "state", field("findings.state", STATES)),
        ("/findings/0", "message", field("findings.message", TEXT)),
        ("/findings/0", "span", field("findings.span", "an object")),
        (
            "/findings/0/span",
            "file",
            field("findings.span.file", TEXT),
        ),
        (
            "/findings/0/span",
            "line",
            field("findings.span.line", LINE),
        ),
        ("/findings/0", "chain", field("findings.chain", "a list")),
        (
            "/findings/0/chain/0",
            "file",
            field("findings.chain.file", TEXT),
        ),
        (
            "/findings/0/chain/0",
            "line",
            field("findings.chain.line", LINE),
        ),
        (
            "/findings/0/chain/0",
            "imports",
            field("findings.chain.imports", TEXT),
        ),
        (
            "/findings/0/chain/0",
            "edge",
            field("findings.chain.edge", EDGES),
        ),
        (
            "/findings/0/chain/0",
            "when",
            field(
                "findings.chain.when",
                "`at import`, `later` or `for types only`",
            ),
        ),
        (
            "/findings/0/chain/0",
            "mechanism",
            field("findings.chain.mechanism", TEXT),
        ),
        (
            "/findings/0",
            "fingerprint",
            field("findings.fingerprint", TEXTS),
        ),
    ];

    assert_eq!(fields.len(), 23);
    for (place, key, refused) in fields {
        let line = planted(|value| {
            value
                .pointer_mut(place)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(key);
        });
        assert_eq!(Record::read(&line), Err(refused), "{place}/{key}");
    }
}

/// A value outside those that the page lists for a field is refused.
///
/// Scenario: the example record is read with one value planted at a time: a rule's mode `loud` and verdict `maybe`, a finding's verdict `kept` and `not_judged`, its state `old`, its hop's edge `eager`, its span's line `0` and `-1`, an empty message, a fingerprint that holds a number, and one that holds an empty name.
///
/// Expected behavior:
/// - each of the eleven is refused at its field, with the values that the page lists there or the form it gives.
#[test]
fn a_value_outside_those_that_the_page_lists_for_a_field_is_refused() {
    let values = [
        ("/rules/0/mode", json!("loud"), field("rules.mode", MODES)),
        (
            "/rules/0/verdict",
            json!("maybe"),
            field("rules.verdict", VERDICTS),
        ),
        (
            "/findings/0/verdict",
            json!("kept"),
            field("findings.verdict", FOUND),
        ),
        (
            "/findings/0/verdict",
            json!("not_judged"),
            field("findings.verdict", FOUND),
        ),
        (
            "/findings/0/state",
            json!("old"),
            field("findings.state", STATES),
        ),
        (
            "/findings/0/chain/0/edge",
            json!("eager"),
            field("findings.chain.edge", EDGES),
        ),
        (
            "/findings/0/span/line",
            json!(0),
            field("findings.span.line", LINE),
        ),
        (
            "/findings/0/span/line",
            json!(-1),
            field("findings.span.line", LINE),
        ),
        (
            "/findings/0/message",
            json!(""),
            field("findings.message", TEXT),
        ),
        (
            "/findings/0/fingerprint",
            json!(["billing/ledger", 7]),
            field("findings.fingerprint", TEXTS),
        ),
        (
            "/findings/0/fingerprint",
            json!(["billing/ledger", ""]),
            field("findings.fingerprint", TEXTS),
        ),
    ];

    assert_eq!(values.len(), 11);
    for (place, given, refused) in values {
        let line = planted(|value| *value.pointer_mut(place).unwrap() = given.clone());
        assert_eq!(Record::read(&line), Err(refused), "{place} = {given}");
    }
}

/// A record that does not hold a statement of section 6 is refused, naming the statement and where it fails, and the example holds them all.
///
/// Scenario: the example record is read as it is, and then with one fault planted at a time: a rule listed twice (6.1); a finding whose code is no rule's, and one whose mode is not its rule's (6.2); a kept rule with a finding, a rule not judged with one, a broken rule whose one finding is possible, a possibly broken rule with no finding and one with a broken finding (6.3); a finding given twice (6.4); an owed finding in a record with no base (6.5).
///
/// Expected behavior:
/// - the example is read;
/// - each of the ten is refused with its statement and the rule's id or the finding's code.
#[test]
fn a_record_that_does_not_hold_a_statement_of_section_6_is_refused() {
    let ledger = "billing/ledger-stays-pure";
    let cycles = "billing/no-cycles";
    let rule = |at: usize, key: &'static str, to: Value| {
        move |value: &mut Value| value["rules"][at][key] = to
    };
    let finding =
        |key: &'static str, to: Value| move |value: &mut Value| value["findings"][0][key] = to;
    let planted_faults: [(String, RecordError); 10] = [
        (
            planted(|value| {
                let first = value["rules"][0].clone();
                value["rules"].as_array_mut().unwrap().push(first);
            }),
            unheld("6.1", ledger),
        ),
        (
            planted(finding("code", json!("billing/elsewhere"))),
            unheld("6.2", "billing/elsewhere"),
        ),
        (
            planted(finding("mode", json!("report"))),
            unheld("6.2", ledger),
        ),
        (
            planted(rule(0, "verdict", json!("kept"))),
            unheld("6.3", ledger),
        ),
        (
            planted(rule(0, "verdict", json!("not_judged"))),
            unheld("6.3", ledger),
        ),
        (
            planted(finding("verdict", json!("possibly_broken"))),
            unheld("6.3", ledger),
        ),
        (
            planted(rule(1, "verdict", json!("possibly_broken"))),
            unheld("6.3", cycles),
        ),
        (
            planted(rule(0, "verdict", json!("possibly_broken"))),
            unheld("6.3", ledger),
        ),
        (
            planted(|value| {
                let first = value["findings"][0].clone();
                value["findings"].as_array_mut().unwrap().push(first);
            }),
            unheld("6.4", ledger),
        ),
        (
            planted(|value| {
                value.as_object_mut().unwrap().remove("base");
                value["findings"][0]["state"] = json!("owed");
            }),
            unheld("6.5", ledger),
        ),
    ];

    assert_eq!(Record::read(EXAMPLE), Ok(example()));
    for (line, refused) in planted_faults {
        assert_eq!(Record::read(&line), Err(refused.clone()), "{refused}");
    }
}

/// Two records that list the same rules and findings in two orders are read as one record.
///
/// Scenario: the example record gains a second finding of its broken rule, one that is possible; the record is read with its rules and its findings as given, and again with each list reversed.
///
/// Expected behavior:
/// - both are read, and the two records are equal;
/// - the rules are in the order of their ids, and the findings in the order of their fingerprints under one code.
#[test]
fn two_orders_of_the_same_rules_and_findings_are_read_as_one_record() {
    let grown = |reversed: bool| {
        planted(|value| {
            let mut second = value["findings"][0].clone();
            second["verdict"] = json!("possibly_broken");
            second["fingerprint"] = json!(["billing/ledger", "billing/audit.py"]);
            value["findings"].as_array_mut().unwrap().push(second);
            if reversed {
                value["findings"].as_array_mut().unwrap().reverse();
                value["rules"].as_array_mut().unwrap().reverse();
            }
        })
    };

    let (given, reversed) = (Record::read(&grown(false)), Record::read(&grown(true)));

    let given = given.unwrap();
    assert_eq!(Ok(given.clone()), reversed);
    let ids: Vec<&str> = given.rules.iter().map(|rule| rule.id.as_str()).collect();
    assert_eq!(ids, ["billing/ledger-stays-pure", "billing/no-cycles"]);
    let fingerprints: Vec<(&str, Verdict)> = given
        .findings
        .iter()
        .map(|finding| (finding.fingerprint[1].as_str(), finding.verdict))
        .collect();
    assert_eq!(
        fingerprints,
        [
            ("billing/audit.py", Verdict::PossiblyBroken),
            ("billing/client.py", Verdict::Broken)
        ]
    );
}

/// A line that is not JSON, or is JSON and no object, is refused as such.
///
/// Scenario: the reader is given `not json`, then `[1]`.
///
/// Expected behavior:
/// - the first is refused as not JSON, with the parser's words;
/// - the second is refused as no object.
#[test]
fn a_line_that_is_not_json_or_no_object_is_refused_as_such() {
    let (text, list) = (Record::read("not json"), Record::read("[1]"));

    assert!(matches!(text, Err(RecordError::NotJson(said)) if said.starts_with("expected ident")));
    assert_eq!(list, Err(RecordError::NotAnObject));
}
