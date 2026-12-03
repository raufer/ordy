// SPDX-License-Identifier: MIT OR Apache-2.0
//! The page's example record, as the tests read it: its line, the record it states, and the line changed for a planted case.

use crate::{Edge, Finding, Hop, HopWord, Mode, Record, RuleRecord, Span, State, Verdict};

/// The example record of section 1 of `docs/spec/record.md`, written out.
pub(super) const EXAMPLE: &str = r#"{"format_version":0,"producer":"ordy 0.1.0","commit":"c2","base":"c1","rules":[{"id":"billing/ledger-stays-pure","mode":"hold","verdict":"broken"},{"id":"billing/no-cycles","mode":"report","verdict":"kept"}],"findings":[{"code":"billing/ledger-stays-pure","mode":"hold","verdict":"broken","state":"new","message":"billing/ledger can now load billing/client.","span":{"file":"billing/ledger/post.py","line":3},"chain":[{"file":"billing/ledger/post.py","line":3,"imports":"billing/client.py","edge":"certain","when":"at import","mechanism":"import statement"}],"why":"A ledger states its rules in its own words.","fix":"Call the client from the application through a port.","fingerprint":["billing/ledger","billing/client.py"]}]}"#;

/// Returns the record that [`EXAMPLE`] states, field by field as the page gives each.
pub(super) fn example() -> Record {
    Record {
        producer: "ordy 0.1.0".to_owned(),
        commit: "c2".to_owned(),
        base: Some("c1".to_owned()),
        rules: vec![
            RuleRecord {
                id: "billing/ledger-stays-pure".to_owned(),
                mode: Mode::Hold,
                verdict: Verdict::Broken,
            },
            RuleRecord {
                id: "billing/no-cycles".to_owned(),
                mode: Mode::Report,
                verdict: Verdict::Kept,
            },
        ],
        findings: vec![Finding {
            code: "billing/ledger-stays-pure".to_owned(),
            mode: Mode::Hold,
            verdict: Verdict::Broken,
            state: State::New,
            message: "billing/ledger can now load billing/client.".to_owned(),
            span: Span {
                file: "billing/ledger/post.py".to_owned(),
                line: 3,
            },
            chain: vec![Hop {
                file: "billing/ledger/post.py".to_owned(),
                line: Some(3),
                imports: "billing/client.py".to_owned(),
                edge: Edge::Certain,
                when: HopWord::AtImport,
                mechanism: "import statement".to_owned(),
            }],
            why: Some("A ledger states its rules in its own words.".to_owned()),
            fix: Some("Call the client from the application through a port.".to_owned()),
            fingerprint: vec!["billing/ledger".to_owned(), "billing/client.py".to_owned()],
        }],
    }
}

/// Returns [`EXAMPLE`] as JSON, changed by `plant`, written again as one line.
pub(super) fn planted(plant: impl FnOnce(&mut serde_json::Value)) -> String {
    let mut value: serde_json::Value = serde_json::from_str(EXAMPLE).unwrap();
    plant(&mut value);
    value.to_string()
}
