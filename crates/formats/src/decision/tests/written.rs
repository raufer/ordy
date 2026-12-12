// SPDX-License-Identifier: MIT OR Apache-2.0
//! A decision's record as a run writes it: the three optional fields, `at_least`, `chain` and `paths`, written where the record holds them, read back the same, and valid against the committed schema.

use serde_json::Value;

use crate::{
    DECISION_SCHEMA, Decided, Decision, Edge, Hop, HopWord, Link, Tested, TestedBy, Unnarrowed,
    UnnarrowedBy,
};

/// Returns a test's record of `path`, owed by a recording through `chain`.
fn tested(path: &str, chain: Option<Vec<Link>>) -> Tested {
    Tested {
        path: path.to_owned(),
        by: TestedBy::Recorded,
        says: "It opens `shop/rates.yaml`.".to_owned(),
        chain,
    }
}

/// Returns a decision of `decided`, against `c1`, of a change that touches two paths.
fn decision(decided: Decided) -> Decision {
    Decision {
        producer: "ordy 0.1.0".to_owned(),
        base: "c1".to_owned(),
        commit: "c2".to_owned(),
        changed: vec!["shop/rates.py".to_owned(), "shop/rates.yaml".to_owned()],
        recording: Some("r7".to_owned()),
        decided,
    }
}

/// A written record holds each optional field where the decision does, reads back as the same decision, and meets the schema.
///
/// Scenario: a narrowed decision whose test holds a chain of an edge of the graph and a use that a recording shows; and a decision that is everything, by `unread` about one path and by `ceiling`, with that test owed at least, and once with nothing owed at least.
///
/// Expected behavior:
/// - each line reads back as its decision, and meets the schema;
/// - the narrowed line holds the chain, its last hop with no `when`; the everything line holds `paths` on `unread` alone, and `at_least`, which the last line leaves out.
#[test]
fn a_written_record_holds_its_optional_fields_and_reads_back_the_same() {
    let edge = Hop {
        file: "tests/test_rates.py".to_owned(),
        line: Some(2),
        imports: "shop/files.py".to_owned(),
        edge: Edge::Certain,
        when: HopWord::AtImport,
        mechanism: "import statement".to_owned(),
    };
    let used = Link::Recorded {
        file: "shop/files.py".to_owned(),
        imports: "shop/rates.yaml".to_owned(),
    };
    let chain = Some(vec![Link::Edge(edge), used]);
    let grounds = vec![
        Unnarrowed {
            by: UnnarrowedBy::Unread,
            says: "Nothing says which tests use `docs/notes.txt`.".to_owned(),
            paths: vec!["docs/notes.txt".to_owned()],
        },
        Unnarrowed {
            by: UnnarrowedBy::Ceiling,
            says: "Most tests are owed.".to_owned(),
            paths: Vec::new(),
        },
    ];
    let narrowed = decision(Decided::Narrowed(vec![tested(
        "tests/test_rates.py",
        chain.clone(),
    )]));
    let everything = decision(Decided::Everything {
        grounds: grounds.clone(),
        at_least: Some(vec![tested("tests/test_rates.py", chain)]),
    });
    let bare = decision(Decided::Everything {
        grounds,
        at_least: None,
    });
    let schema: Value = serde_json::from_str(DECISION_SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();

    let lines = [&narrowed, &everything, &bare].map(Decision::line);

    let values = lines
        .clone()
        .map(|line| serde_json::from_str::<Value>(&line).unwrap());
    let read = lines.clone().map(|line| Decision::read(&line));
    assert_eq!(read, [Ok(narrowed), Ok(everything), Ok(bare)]);
    assert!(values.iter().all(|value| validator.is_valid(value)));
    let last = &values[0]["tests"][0]["chain"][1];
    assert_eq!(
        (last.get("when"), &last["mechanism"]),
        (None, &Value::from("recorded"))
    );
    let paths: Vec<Option<&Value>> = (0..2)
        .map(|at| values[1]["grounds"][at].get("paths"))
        .collect();
    assert_eq!(paths, [Some(&serde_json::json!(["docs/notes.txt"])), None]);
    assert_eq!(values[1]["at_least"][0]["path"], "tests/test_rates.py");
    assert_eq!(values[2].get("at_least"), None);
}
